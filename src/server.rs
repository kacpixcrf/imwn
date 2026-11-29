use axum::{routing::{get, post}, Router};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use crate::{
    config::Config,
    handlers::{
        api::{
            chat::{broadcast_command, broadcast_message, send_command, send_message},
            control::{broadcast_disconnect, disconnect_player, join_server},
            players::{get_player, get_player_chat, list_players},
        },
        ws_handler::ws_handler,
    },
    state::{AppState, SharedState},
};

pub fn build(config: &Config, db: PgPool) -> (Router, SharedState) {
    let state: SharedState = Arc::new(AppState::new(db));

    let router = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/players", get(list_players))
        .route("/api/players/{uuid}", get(get_player))
        .route("/api/players/{uuid}/chat", get(get_player_chat))
        .route("/api/chat/command", post(send_command))
        .route("/api/chat/message", post(send_message))
        .route("/api/chat/broadcast/command", post(broadcast_command))
        .route("/api/chat/broadcast/message", post(broadcast_message))
        .route("/api/control/join", post(join_server))
        .route("/api/control/disconnect", post(disconnect_player))
        .route("/api/control/broadcast/disconnect", post(broadcast_disconnect))
        .layer(axum::extract::Extension(config.api_key.clone()))
        .layer(CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any))
        .with_state(state.clone());

    (router, state)
}
