use axum::{routing::{get, post}, Router};
use axum::http::header;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use crate::{
    config::Config,
    handlers::{
        api::{
            chat::{send_command, send_message},
            control::{disconnect_player, join_server, show_text, respawn, close_screen, open_url, drop_item, quit_game, move_player, get_inventory},
            database::{db_chat, db_player, db_players, db_clear},
            players::{get_player, get_player_chat, list_players},
        },
        ws_handler::ws_handler,
        ws_web_handler::ws_web_handler,
    },
    state::{AppState, SharedState},
};

pub fn build(config: &Config, db: PgPool) -> (Router, SharedState) {
    let state: SharedState = Arc::new(AppState::new(db));

    let router = Router::new()
        .route("/ws", get(ws_handler))
        .route("/ws/web", get(ws_web_handler))
        .route("/api/players", get(list_players))
        .route("/api/players/{uuid}", get(get_player))
        .route("/api/players/{uuid}/chat", get(get_player_chat))
        .route("/api/chat/command", post(send_command))
        .route("/api/chat/message", post(send_message))
        .route("/api/control/join", post(join_server))
        .route("/api/control/disconnect", post(disconnect_player))
        .route("/api/control/text", post(show_text))
        .route("/api/control/respawn", post(respawn))
        .route("/api/control/close_screen", post(close_screen))
        .route("/api/control/open_url", post(open_url))
        .route("/api/control/drop_item", post(drop_item))
        .route("/api/control/quit", post(quit_game))
        .route("/api/control/move", post(move_player))
        .route("/api/control/inventory", post(get_inventory))
        .route("/api/db/players", get(db_players))
        .route("/api/db/players/{uuid}", get(db_player))
        .route("/api/db/chat", get(db_chat))
        .route("/api/db/clear", post(db_clear))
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
