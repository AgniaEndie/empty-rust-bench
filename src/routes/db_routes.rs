use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use rusqlite::{OptionalExtension, params};
use crate::models::something_models::{Something, SomethingDto};
use crate::utils::db_utils::{row_to_item, Db};
use crate::utils::handler_utils::AppError;

pub async fn add_something(
    State(db): State<Db>,
    Json(dto): Json<SomethingDto>,
) -> Result<(StatusCode, Json<Something>), AppError> {
    let connection = db.lock().unwrap();
         connection.execute_batch(
        "PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA cache_size = -64000;
        PRAGMA temp_store = MEMORY;
        PRAGMA mmap_size = 268435456;",
    )
    .expect("failed to set pragmas");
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
     connection.execute_batch(
        "PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA cache_size = -64000;
        PRAGMA temp_store = MEMORY;
        PRAGMA mmap_size = 268435456;",
    )
    .expect("failed to set pragmas");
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