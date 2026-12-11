use crate::models::something_models::Something;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};

pub type Db = Arc<Mutex<Connection>>;

pub fn open_db(path: &str) -> rusqlite::Result<Connection> {
    let connection = Connection::open(path)?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    connection.execute_batch(
        // language=SQLite
        "CREATE TABLE IF NOT EXISTS somethings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL
            );",
    )?;
    Ok(connection)
}

pub fn row_to_item(r: &rusqlite::Row) -> rusqlite::Result<Something> {
    Ok(Something {
        id: r.get(0)?,
        name: r.get(1)?,
    })
}
