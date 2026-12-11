use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use rug::{Complete, Integer};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

mod db;

type Db = Arc<Mutex<Connection>>;

struct AppError(rusqlite::Error);

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError(e)
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()).into_response()
    }
}

#[derive(Serialize)]
struct Something {
    id: i64,
    name: String,
}

#[derive(Deserialize)]
struct SomethingDto {
    name: String,
}

#[tokio::main]
async fn main() {
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "./my_db".into());
    let db: Db = Arc::new(Mutex::new(open_db(&db_path).expect("Open db")));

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

fn open_db(path: &str) -> rusqlite::Result<Connection> {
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

fn row_to_item(r: &rusqlite::Row) -> rusqlite::Result<Something> {
    Ok(Something {
        id: r.get(0)?,
        name: r.get(1)?,
    })
}

async fn add_something(
    State(db): State<Db>,
    Json(dto): Json<SomethingDto>,
) -> Result<(StatusCode, Json<Something>), AppError> {
    let connection = db.lock().unwrap();
    connection.execute(
        // language=SQLite
        "INSERT INTO somethings (name) VALUES (?1)",
        params![dto.name],
    )?;
    let something = Something {
        id: connection.last_insert_rowid(),
        name: dto.name,
    };
    Ok((StatusCode::CREATED, Json(something)))
}

async fn get_something(
    State(db): State<Db>,
    Path(id): Path<i64>,
) -> Result<Result<Json<Something>, StatusCode>, AppError> {
    let connection = db.lock().unwrap();
    let something = connection
        .query_row(
            // language=SQLite
            "SELECT * FROM somethings
             WHERE id = ?1",
            params![id],
            row_to_item,
        )
        .optional()?;
    Ok(something.map(Json).ok_or(StatusCode::NOT_FOUND))
}

async fn get_handler(Path(n): Path<i32>, Query(k): Query<MyQuery>) -> String {
    let result;
    if let (Some(a), Some(b)) = (k.a, k.b) {
        result = a + b;
    } else {
        result = 0;
    }
    format!("Get number: {n}\nResult: {result}")
}

async fn factorial_handle(Path(n): Path<u32>) -> String {
    Integer::factorial(n).complete().to_string()
}

async fn hello_handler() -> String {
    String::from("Привет Масюша")
}

#[derive(Deserialize)]
struct MyQuery {
    a: Option<i32>,
    b: Option<i32>,
}
