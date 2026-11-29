use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{db::{chat_repo, player_repo}, error::AppError, state::SharedState, ws::message::ServerMessage};
use super::common::{authenticate, check_rate_limits, dispatch_in_game, resolve_targets};

#[derive(Deserialize)]
pub struct CommandRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub command: String,
}

#[derive(Deserialize)]
pub struct MessageRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub message: String,
}

pub async fn send_command(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<CommandRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    check_rate_limits(&state, &uuids)?;
    for uuid in &uuids {
        if let Some(player) = state.get_player(uuid) {
            let _ = player_repo::upsert(&state.db, uuid, &player.name, None, None).await;
            let _ = chat_repo::insert(&state.db, uuid, "command", &body.command).await;
        } else if let Ok(Some(_)) = player_repo::get_by_uuid(&state.db, uuid).await {
            let _ = chat_repo::insert(&state.db, uuid, "command", &body.command).await;
        }
    }
    Ok(dispatch_in_game(&state, uuids, ServerMessage::Command { command: body.command }))
}

pub async fn send_message(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MessageRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    check_rate_limits(&state, &uuids)?;
    for uuid in &uuids {
        if let Some(player) = state.get_player(uuid) {
            let _ = player_repo::upsert(&state.db, uuid, &player.name, None, None).await;
            let _ = chat_repo::insert(&state.db, uuid, "sent", &body.message).await;
        } else if let Ok(Some(_)) = player_repo::get_by_uuid(&state.db, uuid).await {
            let _ = chat_repo::insert(&state.db, uuid, "sent", &body.message).await;
        }
    }
    Ok(dispatch_in_game(&state, uuids, ServerMessage::ChatMessage { message: body.message }))
}
