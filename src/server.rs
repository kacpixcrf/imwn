use axum::{routing::{get, post}, Router};
use axum::http::header;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use crate::{
    config::Config,
    handlers::{
        api::{
            chat::{all_command, all_message, send_command, send_message},
            control::{all_disconnect, all_join, disconnect_player, join_server},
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
        .route("/api/chat/all/command", post(all_command))
        .route("/api/chat/all/message", post(all_message))
        .route("/api/control/join", post(join_server))
        .route("/api/control/disconnect", post(disconnect_player))
        .route("/api/control/all/disconnect", post(all_disconnect))
        .route("/api/control/all/join", post(all_join))
        .layer(axum::extract::Extension(config.api_key.clone()))
        .layer(CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
            ]))
        .with_state(state.clone());

    (router, state)
}
