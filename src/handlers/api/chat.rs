use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{error::AppError, state::SharedState, ws::message::ServerMessage};
use super::common::{authenticate, check_rate_limits, dispatch_many, resolve_targets};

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
pub struct BroadcastCommandRequest {
    pub command: String,
}

#[derive(Deserialize)]
pub struct BroadcastMessageRequest {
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
    Ok(dispatch_many(&state, uuids, ServerMessage::Command { command: body.command }))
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
    Ok(dispatch_many(&state, uuids, ServerMessage::ChatMessage { message: body.message }))
}

pub async fn broadcast_command(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<BroadcastCommandRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = state.all_connected_uuids();
    Ok(dispatch_many(&state, uuids, ServerMessage::Command { command: body.command }))
}

pub async fn broadcast_message(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<BroadcastMessageRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = state.all_connected_uuids();
    Ok(dispatch_many(&state, uuids, ServerMessage::ChatMessage { message: body.message }))
}
