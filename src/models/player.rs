use serde::Serialize;
use std::time::Instant;
use crate::models::game_state::GameState;
use crate::ws::message::InventoryItem;

#[derive(Debug, Clone, Serialize)]
pub struct Player {
    pub uuid: String,
    pub name: String,
    #[serde(flatten)]
    pub game_state: GameState,
    #[serde(skip)]
    pub connected_at: Instant,
    pub inventory: Vec<InventoryItem>,
}
