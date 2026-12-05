use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use crate::{
    db::chat_repo,
    error::AppError,
    models::game_state::GameState,
    state::SharedState,
};
use super::common::authenticate;

#[derive(Deserialize)]
pub struct ChatQuery {
    pub limit: Option<i64>,
}

pub async fn list_players(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let players = state.all_players();
    let summary: Vec<serde_json::Value> = players.into_iter().map(|p| {
        match &p.game_state {
            GameState::Menu => json!({
                "uuid": p.uuid,
                "name": p.name,
                "state": "menu",
            }),
            GameState::Singleplayer { world, dimension, x, y, z, health, food } => json!({
                "uuid": p.uuid,
                "name": p.name,
                "state": "singleplayer",
                "world": world,
                "dimension": dimension,
                "x": x,
                "y": y,
                "z": z,
                "health": health,
                "food": food,
            }),
            GameState::Multiplayer { ip, port, dimension, x, y, z, health, food } => json!({
                "uuid": p.uuid,
                "name": p.name,
                "state": "on_server",
                "ip": ip,
                "port": port,
                "dimension": dimension,
                "x": x,
                "y": y,
                "z": z,
                "health": health,
                "food": food,
            }),
        }
    }).collect();
    Ok(Json(json!(summary)))
}

pub async fn get_player(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Path(uuid): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    match state.get_player(&uuid) {
        Some(player) => Ok(Json(serde_json::to_value(&player).unwrap_or(json!({})))),
        None => Err(AppError::PlayerNotFound),
    }
}

pub async fn get_player_chat(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Path(uuid): Path<String>,
    Query(params): Query<ChatQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let limit = params.limit.unwrap_or(50).min(200);
    let entries = chat_repo::get_for_player(&state.db, &uuid, limit)
        .await
        .map_err(|_| AppError::PlayerNotFound)?;
    Ok(Json(json!(entries)))
}
