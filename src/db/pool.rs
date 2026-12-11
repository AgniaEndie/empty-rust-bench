use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, types::Value};
use tokio::sync::{mpsc, oneshot};
use crate::error::AppError;

type BoxedAny = Box<dyn Any + Send>;
type Mapper = Box<dyn FnOnce(&Row<'_>) -> rusqlite::Result<BoxedAny> + Send>;

struct WriteCmd {
    sql: String,
    params: Vec<Value>,
    ack: oneshot::Sender<Result<usize, AppError>>,
}

struct ReadCmd {
    sql: String,
    params: Vec<Value>,
    mapper: Mapper,
    ack: oneshot::Sender<Result<Option<BoxedAny>, AppError>>,
}

pub trait DbPool: Clone + Send + Sync + 'static {
    async fn try_execute(&self, sql: impl Into<String>, params: Vec<Value>) -> Result<usize, AppError>;

    async fn read<T, F>(
        &self,
        sql: impl Into<String>,
        params: Vec<Value>,
        mapper: F,
    ) -> Result<Option<T>, AppError>
    where
        T: Send + 'static,
        F: FnOnce(&Row<'_>) -> rusqlite::Result<T> + Send + 'static;
}

pub type AppPool = SqliteWritePool;

#[derive(Clone)]
pub struct SqliteWritePool {
    write_tx: mpsc::Sender<WriteCmd>,
    read_txs: Arc<[mpsc::Sender<ReadCmd>]>,
    rr_idx: Arc<AtomicUsize>,
}

impl DbPool for SqliteWritePool {
    async fn try_execute(&self, sql: impl Into<String>, params: Vec<Value>) -> Result<usize, AppError> {
        let (ack_tx, ack_rx) = oneshot::channel();
        let cmd = WriteCmd {
            sql: sql.into(),
            params,
            ack: ack_tx,
        };

        self.write_tx
            .try_send(cmd)
            .map_err(|_| AppError::PoolError("очередь на запись закончилась".into()))?;

        ack_rx
            .await
            .map_err(|_| AppError::PoolError("Воркер записи упал".into()))?
    }

    async fn read<T, F>(
        &self,
        sql: impl Into<String>,
        params: Vec<Value>,
        mapper: F,
    ) -> Result<Option<T>, AppError>
    where
        T: Send + 'static,
        F: FnOnce(&Row<'_>) -> rusqlite::Result<T> + Send + 'static,
    {
        let (ack_tx, ack_rx) = oneshot::channel();
        let cmd = ReadCmd {
            sql: sql.into(),
            params,
            mapper: Box::new(move |row| Ok(Box::new(mapper(row)?))),
            ack: ack_tx,
        };

        // Lock-free выбор канала читателя по кругу (Round-Robin)
        let idx = self.rr_idx.fetch_add(1, Ordering::Relaxed) % self.read_txs.len();
        self.read_txs[idx]
            .try_send(cmd)
            .map_err(|_| AppError::PoolError("очередь на чтение закончилась".into()))?;

        let raw_opt = ack_rx
            .await
            .map_err(|_| AppError::PoolError("Воркер чтения упал".into()))??;

        match raw_opt {
            Some(boxed) => {
                let val = boxed
                    .downcast::<T>()
                    .map_err(|_| AppError::PoolError("ошибка типа при чтении".into()))?;
                Ok(Some(*val))
            }
            None => Ok(None),
        }
    }
}

impl SqliteWritePool {
    pub fn new(db_path: &str, queue_capacity: usize) -> Result<AppPool, AppError> {
        let (write_tx, mut write_rx) = mpsc::channel::<WriteCmd>(queue_capacity);

        // 1. Выделенный поток записи с микро-батчингом транзакций
        let write_path = db_path.to_string();
        std::thread::spawn(move || {
            let mut conn = Connection::open(write_path).expect("failed to open sqlite for write");
            let _ = conn.execute_batch(
                "PRAGMA journal_mode = WAL;
                 PRAGMA synchronous = NORMAL;
                 PRAGMA cache_size = -64000;
                 PRAGMA temp_store = MEMORY;
                 PRAGMA mmap_size = 268435456;",
            );

            let mut batch = Vec::with_capacity(64);
            while let Some(first) = write_rx.blocking_recv() {
                batch.push(first);
                while batch.len() < 64 {
                    match write_rx.try_recv() {
                        Ok(cmd) => batch.push(cmd),
                        Err(_) => break,
                    }
                }

                let Ok(tx) = conn.transaction() else {
                    for cmd in batch.drain(..) {
                        let _ = cmd.ack.send(Err(AppError::PoolError("Ошибка старта транзакции".into())));
                    }
                    continue;
                };

                // Собираем результаты пачки, но отправляем ack ТОЛЬКО после tx.commit(),
                // чтобы читатели гарантированно видели закоммиченные данные
                let mut pending_acks = Vec::with_capacity(batch.len());
                for cmd in batch.drain(..) {
                    let res = tx
                        .prepare_cached(&cmd.sql)
                        .and_then(|mut stmt| stmt.execute(rusqlite::params_from_iter(cmd.params)))
                        .map(|_| usize::try_from(tx.last_insert_rowid()).unwrap_or(0))
                        .map_err(|e| AppError::PoolError(e.to_string()));
                    pending_acks.push((cmd.ack, res));
                }

                if let Err(e) = tx.commit() {
                    let err_msg = e.to_string();
                    for (ack, _) in pending_acks {
                        let _ = ack.send(Err(AppError::PoolError(err_msg.clone())));
                    }
                } else {
                    for (ack, res) in pending_acks {
                        let _ = ack.send(res);
                    }
                }
            }
        });

        // 2. Lock-free пул из 8 потоков-читателей (свой канал на каждый поток)
        let readers_count = 8;
        let mut read_txs = Vec::with_capacity(readers_count);
        let per_reader_cap = (queue_capacity / readers_count).max(32);

        for _ in 0..readers_count {
            let (r_tx, mut r_rx) = mpsc::channel::<ReadCmd>(per_reader_cap);
            read_txs.push(r_tx);

            let read_path = db_path.to_string();
            std::thread::spawn(move || {
                let conn = Connection::open_with_flags(
                    read_path,
                    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
                )
                .expect("failed to open sqlite for read");

                let _ = conn.execute_batch(
                    "PRAGMA cache_size = -32000;
                     PRAGMA temp_store = MEMORY;
                     PRAGMA mmap_size = 268435456;",
                );

                while let Some(cmd) = r_rx.blocking_recv() {
                    let res = (|| -> Result<Option<BoxedAny>, AppError> {
                        let mut stmt = conn
                            .prepare_cached(&cmd.sql)
                            .map_err(|e| AppError::PoolError(e.to_string()))?;

                        stmt.query_row(rusqlite::params_from_iter(cmd.params), cmd.mapper)
                            .optional()
                            .map_err(|e| AppError::PoolError(e.to_string()))
                    })();

                    let _ = cmd.ack.send(res);
                }
            });
        }

        Ok(Self {
            write_tx,
            read_txs: read_txs.into(),
            rr_idx: Arc::new(AtomicUsize::new(0)),
        })
    }
}
