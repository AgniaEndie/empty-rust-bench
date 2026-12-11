use crate::{db::pool::AppPool, error::AppError};

#[derive(Clone)]
pub struct AppState{
    pub pool : AppPool
}

pub fn build_container() -> Result<AppState, AppError> {
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "./my_db".into());
    let db_queue_depth: usize = std::env::var("DB_QUEUE_DEPTH")
    .ok()
    .and_then(|v| v.parse().ok())
    .unwrap_or(10);
    let db_worker_count: usize = std::env::var("DB_WORKER_COUNT")
    .ok()
    .and_then(|v| v.parse().ok())
    .unwrap_or(8);

    let pool = AppPool::new(db_path.as_str(), db_queue_depth, db_worker_count)?;
    
    let state = AppState{
        pool
    };

    Ok(state)
}