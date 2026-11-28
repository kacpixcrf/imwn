use axum::{routing::{get, post}, Router};
use std::sync::Arc;
use crate::{
    config::Config,
    handlers::{
        api_handler::{list_players, send_command, send_message},
        ws_handler::ws_handler,
    },
    state::{AppState, SharedState},
};

pub fn build(config: &Config) -> (Router, SharedState) {
    let state: SharedState = Arc::new(AppState::new());

    let router = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/players", get(list_players))
        .route("/api/command", post(send_command))
        .route("/api/message", post(send_message))
        .layer(axum::extract::Extension(config.api_key.clone()))
        .with_state(state.clone());

    (router, state)
}
