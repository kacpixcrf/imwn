use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{db::{chat_repo, player_repo, session_repo}, error::AppError, state::SharedState};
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
    let totals = session_repo::total_seconds_all(&state.db)
        .await
        .unwrap_or_default();
    let totals_map: std::collections::HashMap<String, i64> = totals.into_iter().collect();
    let result: Vec<serde_json::Value> = records.into_iter().map(|p| {
        let secs = totals_map.get(&p.uuid).copied().unwrap_or(0);
        serde_json::json!({
            "uuid": p.uuid,
            "name": p.name,
            "last_seen": p.last_seen,
            "last_server_ip": p.last_server_ip,
            "last_server_port": p.last_server_port,
            "total_seconds": secs,
        })
    }).collect();
    Ok(Json(serde_json::json!(result)))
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
    let total_seconds = session_repo::total_seconds(&state.db, &uuid)
        .await
        .unwrap_or(0);
    let sessions = session_repo::get_for_player(&state.db, &uuid, 50)
        .await
        .unwrap_or_default();
    Ok(Json(serde_json::json!({
        "player": {
            "uuid": player.uuid,
            "name": player.name,
            "last_seen": player.last_seen,
            "last_server_ip": player.last_server_ip,
            "last_server_port": player.last_server_port,
            "total_seconds": total_seconds,
        },
        "chat": chat,
        "sessions": sessions,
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
