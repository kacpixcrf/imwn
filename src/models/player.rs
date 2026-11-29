use serde::Serialize;
use crate::models::game_state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct Player {
    pub uuid: String,
    pub name: String,
    #[serde(flatten)]
    pub game_state: GameState,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerSummary {
    pub uuid: String,
    pub name: String,
    pub state: String,
}
