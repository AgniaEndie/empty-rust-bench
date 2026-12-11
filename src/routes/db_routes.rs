use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use rusqlite::types::Value;
use rusqlite::{OptionalExtension, params};
use crate::db::pool::DbPool;
use crate::di::AppState;
use crate::error::AppError;
use crate::models::something_models::{Something, SomethingDto};
use crate::utils::db_utils::{Db, row_to_item};

pub async fn add_something(
    State(state): State<AppState>,
    Json(dto): Json<SomethingDto>,
) -> Result<(StatusCode, Json<Something>), AppError> {

    let mut params = Vec::new();
    let name = dto.name;
    params.push(Value::Text(name.clone()));

    let raw = state.pool.try_execute("INSERT INTO somethings (name) VALUES (?1)",  params).await?;

    let something = Something {
        id: raw as i64,
        name: name,
    };
    Ok((StatusCode::CREATED, Json(something)))
}

pub async fn get_something(
    State(app_state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Result<Json<Something>, StatusCode>, AppError> {
    let some = app_state
        .pool
        .read(
            "SELECT * FROM somethings WHERE id = ?1",
            vec![Value::Integer(id)],
            row_to_item,
        )
        .await?;

    Ok(some.map(Json).ok_or(StatusCode::NOT_FOUND))
}