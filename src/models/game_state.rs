use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum GameState {
    Menu,
    Singleplayer {
        world: String,
        dimension: String,
        x: f64,
        y: f64,
        z: f64,
        health: f32,
        food: i32,
    },
    Multiplayer {
        ip: String,
        port: u16,
        dimension: String,
        x: f64,
        y: f64,
        z: f64,
        health: f32,
        food: i32,
    },
}
