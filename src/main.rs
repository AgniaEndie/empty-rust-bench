pub mod models;
mod routes;
pub mod utils;

use crate::di::AppState;
use crate::routes::db_routes::{add_something, get_something};
use crate::routes::misc_routes::{factorial_handle, get_handler, hello_handler};
use crate::utils::db_utils::{Db, open_db};
use axum::Router;
use axum::routing::{get, post};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
mod db;
mod di;
mod error;

#[tokio::main]
async fn main() {


    let state = di::build_container().map_err(|e| {
        print!("pizdec : {}", e.msg());
    }).unwrap();

    let router = Router::new()
        .route("/{n}", get(get_handler))
        .route("/hello", get(hello_handler))
        .route("/factorial/{n}", get(factorial_handle))
        .route("/db", post(add_something))
        .route("/db/{id}", get(get_something))
        .with_state(state);
    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("Starting app..."); // очевидно есть нормальные логгеры типо tracing но очевидно не надо использовать синхронные реализации а нужно дёргать асинхронные логгеры
    axum::serve(listener, router).await.unwrap();
}

#[derive(Deserialize)]
struct MyQuery {
    a: Option<i32>,
    b: Option<i32>,
}
