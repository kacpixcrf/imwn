use axum::http::HeaderMap;
use crate::{error::AppError, models::game_state::GameState, state::SharedState, ws::message::ServerMessage};

pub fn resolve_targets(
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

pub fn check_rate_limits(state: &SharedState, uuids: &[String]) -> Result<(), AppError> {
    for uuid in uuids {
        if !state.check_rate_limit(uuid) {
            return Err(AppError::RateLimited);
        }
    }
    Ok(())
}

pub fn dispatch_many(
    state: &SharedState,
    uuids: Vec<String>,
    message: ServerMessage,
) -> axum::Json<serde_json::Value> {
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

    axum::Json(serde_json::json!({ "sent": sent, "not_connected": not_connected }))
}

pub fn dispatch_in_game(
    state: &SharedState,
    uuids: Vec<String>,
    message: ServerMessage,
) -> axum::Json<serde_json::Value> {
    let ws_msg = message.to_ws_message();
    let mut sent = Vec::new();
    let mut not_connected = Vec::new();
    let mut in_menu = Vec::new();

    for uuid in uuids {
        match state.get_player(&uuid).map(|p| p.game_state) {
            Some(GameState::Menu) => in_menu.push(uuid),
            Some(_) => match state.get_sender(&uuid) {
                Some(sender) => {
                    sender.send(ws_msg.clone()).ok();
                    sent.push(uuid);
                }
                None => not_connected.push(uuid),
            },
            None => not_connected.push(uuid),
        }
    }

    axum::Json(serde_json::json!({
        "sent": sent,
        "not_connected": not_connected,
        "in_menu": in_menu
    }))
}

pub fn authenticate(headers: &HeaderMap, expected_key: &str) -> Result<(), AppError> {
    let provided = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    match provided {
        Some(key) if key == expected_key => Ok(()),
        _ => Err(AppError::Unauthorized),
    }
}
