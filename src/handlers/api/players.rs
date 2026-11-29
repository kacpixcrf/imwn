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
    let summary: Vec<serde_json::Value> = players.into_iter().map(|p| {
        let online_seconds = p.connected_at.elapsed().as_secs();
        match &p.game_state {
            GameState::Menu => json!({
                "uuid": p.uuid,
                "name": p.name,
                "state": "menu",
                "online_seconds": online_seconds,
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
                "online_seconds": online_seconds,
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
                "online_seconds": online_seconds,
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
        Some(player) => {
            let online_seconds = player.connected_at.elapsed().as_secs();
            let mut val = serde_json::to_value(&player).unwrap_or(json!({}));
            if let Some(obj) = val.as_object_mut() {
                obj.insert("online_seconds".to_string(), json!(online_seconds));
            }
            Ok(Json(val))
        }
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
