use crate::models::something_models::{Something, SomethingDto};
use crate::utils::db_utils::{Db, row_to_item};
use crate::utils::handler_utils::AppError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use rusqlite::{OptionalExtension, params};

pub fn router() -> Router<Db> {
    Router::new()
        .route("/", post(add_something))
        .route("/{id}", get(get_something))
}

pub async fn add_something(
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

pub async fn get_something(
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
