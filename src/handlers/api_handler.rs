use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{error::AppError, state::SharedState, ws::message::ServerMessage};

#[derive(Deserialize)]
pub struct CommandRequest {
    pub target_uuid: String,
    pub command: String,
}

#[derive(Deserialize)]
pub struct MessageRequest {
    pub target_uuid: String,
    pub message: String,
}

pub async fn list_players(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    Ok(Json(serde_json::json!(state.all_players())))
}

pub async fn send_command(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<CommandRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    dispatch(&state, &body.target_uuid, ServerMessage::Command { command: body.command })
}

pub async fn send_message(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MessageRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    dispatch(&state, &body.target_uuid, ServerMessage::ChatMessage { message: body.message })
}

fn dispatch(
    state: &SharedState,
    target_uuid: &str,
    message: ServerMessage,
) -> Result<Json<serde_json::Value>, AppError> {
    match state.get_sender(target_uuid) {
        Some(sender) => {
            sender.send(message.to_ws_message()).ok();
            Ok(Json(serde_json::json!({ "ok": true })))
        }
        None => Err(AppError::NoModConnected),
    }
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
