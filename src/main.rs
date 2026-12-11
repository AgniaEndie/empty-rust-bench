pub mod models;
mod routes;
pub mod utils;

use crate::routes::db_routes::{add_something, get_something};
use crate::routes::misc_routes::{factorial_handle, get_handler, hello_handler};
use crate::utils::db_utils::{Db, open_db};
use axum::Router;
use axum::routing::{get, post};
use rusqlite::Connection;
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "./my_db".into());
    let db: Db = Arc::new(Mutex::new(open_db(&db_path).expect("Open db")));
    let conn = db.lock().unwrap();
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA cache_size = -64000;
        PRAGMA temp_store = MEMORY;
        PRAGMA mmap_size = 268435456;",
    )
    .expect("failed to set pragmas");
    drop(conn);

    let router = Router::new()
        .route("/{n}", get(get_handler))
        .route("/hello", get(hello_handler))
        .route("/factorial/{n}", get(factorial_handle))
        .route("/db", post(add_something))
        .route("/db/{id}", get(get_something))
        .with_state(db);
    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

#[derive(Deserialize)]
struct MyQuery {
    a: Option<i32>,
    b: Option<i32>,
}
