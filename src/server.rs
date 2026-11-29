use axum::{routing::{get, post}, Router};
use std::sync::Arc;
use crate::{
    config::Config,
    handlers::{
        api_handler::{
            broadcast_command, broadcast_message,
            disconnect_player, get_player, join_server, list_players,
            send_command, send_message,
        },
        ws_handler::ws_handler,
    },
    state::{AppState, SharedState},
};

pub fn build(config: &Config) -> (Router, SharedState) {
    let state: SharedState = Arc::new(AppState::new());

    let router = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/players", get(list_players))
        .route("/api/players/{uuid}", get(get_player))
        .route("/api/chat/command", post(send_command))
        .route("/api/chat/message", post(send_message))
        .route("/api/chat/broadcast/command", post(broadcast_command))
        .route("/api/chat/broadcast/message", post(broadcast_message))
        .route("/api/control/join", post(join_server))
        .route("/api/control/disconnect", post(disconnect_player))
        .layer(axum::extract::Extension(config.api_key.clone()))
        .with_state(state.clone());

    (router, state)
}
