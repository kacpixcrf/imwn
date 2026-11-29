use serde::{Deserialize, Serialize};
use crate::models::game_state::GameState;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InboundMessage {
    StateUpdate {
        uuid: String,
        player_name: String,
        #[serde(flatten)]
        state: GameState,
    },
    ChatSent {
        kind: String,
        content: String,
    },
    InventorySnapshot {
        uuid: String,
        items: Vec<InventoryItem>,
    },
    Pong,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InventoryItem {
    pub slot: i32,
    pub id: String,
    pub name: String,
    pub count: i32,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Command { command: String },
    ChatMessage { message: String },
    JoinServer { ip: String, port: u16 },
    Disconnect { reason: String },
    ShowText {
        text_type: String,
        text: String,
        fade_in: i32,
        stay: i32,
        fade_out: i32,
    },
    Respawn,
    CloseScreen,
    OpenUrl { url: String },
    DropItem { all: bool },
    QuitGame,
    Move { direction: String, duration_ms: u64 },
    GetInventory,
}

impl ServerMessage {
    pub fn to_ws_message(&self) -> axum::extract::ws::Message {
        axum::extract::ws::Message::Text(
            serde_json::to_string(self).unwrap_or_default().into(),
        )
    }
}
