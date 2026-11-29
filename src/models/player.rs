use serde::{Deserialize, Serialize};
use crate::models::game_state::GameState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeathLocation {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dimension: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Player {
    pub uuid: String,
    pub name: String,
    #[serde(flatten)]
    pub game_state: GameState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_death: Option<DeathLocation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerSummary {
    pub uuid: String,
    pub name: String,
    pub state: String,
}
