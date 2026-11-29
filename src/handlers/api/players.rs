use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{
    db::chat_repo,
    error::AppError,
    models::player::PlayerSummary,
    state::SharedState,
};
use super::common::authenticate;

#[derive(Deserialize)]
pub struct PlayersQuery {
    pub name: Option<String>,
}

#[derive(Deserialize)]
pub struct ChatQuery {
    pub limit: Option<i64>,
}

pub async fn list_players(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Query(params): Query<PlayersQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let players = match params.name {
        Some(name) => state.players_by_name(&name),
        None => state.all_players(),
    };
    let summary: Vec<PlayerSummary> = players.into_iter().map(|p| {
        let state_name = match &p.game_state {
            crate::models::game_state::GameState::Menu => "menu",
            crate::models::game_state::GameState::Singleplayer { .. } => "singleplayer",
            crate::models::game_state::GameState::Multiplayer { .. } => "multiplayer",
        };
        PlayerSummary {
            uuid: p.uuid,
            name: p.name,
            state: state_name.to_string(),
        }
    }).collect();
    Ok(Json(serde_json::json!(summary)))
}

pub async fn get_player(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Path(uuid): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    match state.get_player(&uuid) {
        Some(player) => Ok(Json(serde_json::json!(player))),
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
    Ok(Json(serde_json::json!(entries)))
}
