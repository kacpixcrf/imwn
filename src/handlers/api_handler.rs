use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{error::AppError, models::game_state::GameState, state::SharedState, ws::message::ServerMessage};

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
pub struct BroadcastCommandRequest {
    pub command: String,
}

#[derive(Deserialize)]
pub struct BroadcastMessageRequest {
    pub message: String,
}

#[derive(Deserialize)]
pub struct PlayersQuery {
    pub name: Option<String>,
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
    Ok(Json(serde_json::json!(players)))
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

pub async fn send_command(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<CommandRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    check_rate_limits(&state, &uuids)?;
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
    Ok(dispatch_in_game(&state, uuids, ServerMessage::ChatMessage { message: body.message }))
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
    Ok(dispatch_in_game(&state, uuids, ServerMessage::Disconnect { reason }))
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

    Ok(dispatch_many(&state, vec![body.target_uuid], ServerMessage::JoinServer { ip: body.ip, port: body.port }))
}

pub async fn broadcast_command(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<BroadcastCommandRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = state.all_connected_uuids();
    Ok(dispatch_in_game(&state, uuids, ServerMessage::Command { command: body.command }))
}

pub async fn broadcast_message(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<BroadcastMessageRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = state.all_connected_uuids();
    Ok(dispatch_in_game(&state, uuids, ServerMessage::ChatMessage { message: body.message }))
}

fn resolve_targets(
    target_uuid: Option<String>,
    target_uuids: Option<Vec<String>>,
) -> Result<Vec<String>, AppError> {
    match (target_uuid, target_uuids) {
        (Some(uuid), None) => Ok(vec![uuid]),
        (None, Some(uuids)) if !uuids.is_empty() => Ok(uuids),
        (Some(uuid), Some(mut uuids)) => {
            uuids.push(uuid);
            Ok(uuids)
        }
        _ => Err(AppError::BadRequest),
    }
}

fn check_rate_limits(state: &SharedState, uuids: &[String]) -> Result<(), AppError> {
    for uuid in uuids {
        if !state.check_rate_limit(uuid) {
            return Err(AppError::RateLimited);
        }
    }
    Ok(())
}

fn dispatch_in_game(
    state: &SharedState,
    uuids: Vec<String>,
    message: ServerMessage,
) -> Json<serde_json::Value> {
    let ws_msg = message.to_ws_message();
    let mut sent = Vec::new();
    let mut not_connected = Vec::new();
    let mut in_menu = Vec::new();

    for uuid in uuids {
        match state.get_player(&uuid) {
            Some(player) if matches!(player.game_state, GameState::Menu) => {
                in_menu.push(uuid);
            }
            _ => match state.get_sender(&uuid) {
                Some(sender) => {
                    sender.send(ws_msg.clone()).ok();
                    sent.push(uuid);
                }
                None => not_connected.push(uuid),
            },
        }
    }

    Json(serde_json::json!({ "sent": sent, "not_connected": not_connected, "in_menu": in_menu }))
}

fn dispatch_many(
    state: &SharedState,
    uuids: Vec<String>,
    message: ServerMessage,
) -> Json<serde_json::Value> {
    let ws_msg = message.to_ws_message();
    let mut sent = Vec::new();
    let mut not_connected = Vec::new();

    for uuid in uuids {
        match state.get_sender(&uuid) {
            Some(sender) => {
                sender.send(ws_msg.clone()).ok();
                sent.push(uuid);
            }
            None => not_connected.push(uuid),
        }
    }

    Json(serde_json::json!({ "sent": sent, "not_connected": not_connected }))
}

fn authenticate(headers: &HeaderMap, expected_key: &str) -> Result<(), AppError> {
    let provided = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    match provided {
        Some(key) if key == expected_key => Ok(()),
        _ => Err(AppError::Unauthorized),
    }
}
