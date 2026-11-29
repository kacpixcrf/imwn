use serde::{Deserialize, Serialize};
use crate::models::{game_state::GameState, player::DeathLocation};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InboundMessage {
    StateUpdate {
        uuid: String,
        player_name: String,
        #[serde(flatten)]
        state: GameState,
        last_death: Option<DeathLocation>,
    },
    ChatSent {
        kind: String,
        content: String,
    },
    Pong,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Command { command: String },
    ChatMessage { message: String },
    JoinServer { ip: String, port: u16 },
    Disconnect { reason: String },
}

impl ServerMessage {
    pub fn to_ws_message(&self) -> axum::extract::ws::Message {
        axum::extract::ws::Message::Text(
            serde_json::to_string(self).unwrap_or_default().into(),
        )
    }
}
