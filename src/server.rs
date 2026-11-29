use axum::{routing::{get, post}, Router};
use std::sync::Arc;
use crate::{
    config::Config,
    handlers::{
        api::{
            chat::{broadcast_command, broadcast_message, send_command, send_message},
            control::{broadcast_disconnect, disconnect_player, join_server},
            players::{get_player, list_players},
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
        .route("/api/control/broadcast/disconnect", post(broadcast_disconnect))
        .layer(axum::extract::Extension(config.api_key.clone()))
        .with_state(state.clone());

    (router, state)
}
