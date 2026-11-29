use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{error::AppError, models::game_state::GameState, state::SharedState, ws::message::ServerMessage};
use super::common::{authenticate, dispatch_in_game, dispatch_many, resolve_targets};

#[derive(Deserialize)]
pub struct MultiRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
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
pub struct ShowTextRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub text_type: String,
    pub text: String,
    pub fade_in: Option<i32>,
    pub stay: Option<i32>,
    pub fade_out: Option<i32>,
}

#[derive(Deserialize)]
pub struct OpenUrlRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub url: String,
}

#[derive(Deserialize)]
pub struct DropItemRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub all: Option<bool>,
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

    Ok(dispatch_many(
        &state,
        vec![body.target_uuid],
        ServerMessage::JoinServer { ip: body.ip, port: body.port },
    ))
}

pub async fn show_text(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<ShowTextRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    let text_type = match body.text_type.as_str() {
        "title" | "subtitle" | "actionbar" => body.text_type,
        _ => return Err(AppError::BadRequest),
    };
    Ok(dispatch_in_game(&state, uuids, ServerMessage::ShowText {
        text_type,
        text: body.text,
        fade_in: body.fade_in.unwrap_or(10),
        stay: body.stay.unwrap_or(70),
        fade_out: body.fade_out.unwrap_or(20),
    }))
}

pub async fn respawn(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MultiRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    Ok(dispatch_in_game(&state, uuids, ServerMessage::Respawn))
}

pub async fn close_screen(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MultiRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    Ok(dispatch_in_game(&state, uuids, ServerMessage::CloseScreen))
}

pub async fn open_url(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<OpenUrlRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    Ok(dispatch_many(&state, uuids, ServerMessage::OpenUrl { url: body.url }))
}

pub async fn drop_item(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<DropItemRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    Ok(dispatch_in_game(&state, uuids, ServerMessage::DropItem { all: body.all.unwrap_or(false) }))
}

pub async fn quit_game(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MultiRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    Ok(dispatch_many(&state, uuids, ServerMessage::QuitGame))
}

#[derive(Deserialize)]
pub struct MoveRequest {
    pub target_uuid: Option<String>,
    pub target_uuids: Option<Vec<String>>,
    pub direction: String,
    pub duration_ms: Option<u64>,
}

pub async fn move_player(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MoveRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    let valid_dirs = ["forward", "back", "left", "right", "jump", "sneak", "sprint"];
    if !valid_dirs.contains(&body.direction.as_str()) {
        return Err(AppError::BadRequest);
    }
    let duration_ms = body.duration_ms.unwrap_or(500).min(10_000);
    Ok(dispatch_in_game(&state, uuids, ServerMessage::Move {
        direction: body.direction,
        duration_ms,
    }))
}

pub async fn get_inventory(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Json(body): Json<MultiRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let uuids = resolve_targets(body.target_uuid, body.target_uuids)?;
    Ok(dispatch_in_game(&state, uuids, ServerMessage::GetInventory))
}
