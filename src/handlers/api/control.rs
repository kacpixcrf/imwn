use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{error::AppError, models::game_state::GameState, state::SharedState, ws::message::ServerMessage};
use super::common::{authenticate, dispatch_many, resolve_targets};

#[derive(Deserialize)]
pub struct DisconnectRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub reason: Option<String>,
}

#[derive(Deserialize)]
pub struct JoinRequest {
    pub target_uuid: String,
    pub ip: String,
    pub port: u16,
}

#[derive(Deserialize)]
pub struct BroadcastDisconnectRequest {
    pub reason: Option<String>,
}

pub async fn disconnect_player(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<DisconnectRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    let reason = body.reason.unwrap_or_else(|| "Disconnected".to_string());
    Ok(dispatch_many(&state, uuids, ServerMessage::Disconnect { reason }))
}

pub async fn join_server(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<JoinRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;

    let player = state.get_player(&body.target_uuid).ok_or(AppError::PlayerNotFound)?;

    match &player.game_state {
        GameState::Menu => {}
        other => {
            let state_name = match other {
                GameState::Singleplayer { .. } => "singleplayer",
                GameState::Multiplayer { .. } => "on_server",
                GameState::Menu => unreachable!(),
            };
            return Ok(Json(serde_json::json!({
                "error": "player_not_in_menu",
                "current_state": state_name
            })));
        }
    }

    Ok(dispatch_many(
        &state,
        vec![body.target_uuid],
        ServerMessage::JoinServer { ip: body.ip, port: body.port },
    ))
}

pub async fn broadcast_disconnect(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<BroadcastDisconnectRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = state.all_connected_uuids();
    let reason = body.reason.unwrap_or_else(|| "Disconnected".to_string());
    Ok(dispatch_many(&state, uuids, ServerMessage::Disconnect { reason }))
}
