use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{db::{chat_repo, player_repo}, error::AppError, state::SharedState};
use super::common::authenticate;

#[derive(Deserialize)]
pub struct ChatQuery {
    pub limit: Option<i64>,
    pub uuid: Option<String>,
}

pub async fn db_players(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let records = player_repo::get_all(&state.db)
        .await
        .map_err(|_| AppError::InternalError)?;
    Ok(Json(serde_json::json!(records)))
}

pub async fn db_player(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Path(uuid): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let player = player_repo::get_by_uuid(&state.db, &uuid)
        .await
        .map_err(|_| AppError::InternalError)?
        .ok_or(AppError::PlayerNotFound)?;
    let chat = chat_repo::get_for_player(&state.db, &uuid, 100)
        .await
        .map_err(|_| AppError::InternalError)?;
    Ok(Json(serde_json::json!({
        "player": player,
        "chat": chat,
    })))
}

pub async fn db_chat(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Query(params): Query<ChatQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let limit = params.limit.unwrap_or(500).min(1000);
    let entries = match params.uuid.as_deref() {
        Some(uuid) => chat_repo::get_for_player(&state.db, uuid, limit).await,
        None => chat_repo::get_all(&state.db, limit).await,
    }
    .map_err(|_| AppError::InternalError)?;
    Ok(Json(serde_json::json!(entries)))
}

pub async fn db_clear(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    chat_repo::clear(&state.db).await.map_err(|_| AppError::InternalError)?;
    player_repo::clear(&state.db).await.map_err(|_| AppError::InternalError)?;
    Ok(Json(serde_json::json!({ "cleared": true })))
}
