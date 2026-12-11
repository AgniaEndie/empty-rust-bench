mod models;
mod routes;
mod utils;

use crate::routes::{db_routes, misc_routes};
use crate::utils::db_utils::{Db, open_db};
use axum::Router;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "./my_db".into());
    let db: Db = Arc::new(Mutex::new(open_db(&db_path).expect("Open db")));

    let router = Router::new()
        .merge(misc_routes::router())
        .nest("/db", db_routes::router())
        .with_state(db);
    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}
