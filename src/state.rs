use axum::extract::ws::Message;
use dashmap::DashMap;
use std::sync::Arc;
use crate::models::player::Player;

pub type SharedState = Arc<AppState>;
pub type ModSender = tokio::sync::mpsc::UnboundedSender<Message>;

pub struct AppState {
    pub players: DashMap<String, Player>,
    pub mod_connections: DashMap<String, ModSender>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            players: DashMap::new(),
            mod_connections: DashMap::new(),
        }
    }

    pub fn upsert_player(&self, player: Player) {
        self.players.insert(player.uuid.clone(), player);
    }

    pub fn remove_player(&self, uuid: &str) {
        self.players.remove(uuid);
    }

    pub fn all_players(&self) -> Vec<Player> {
        self.players
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn register_connection(&self, uuid: String, sender: ModSender) {
        self.mod_connections.insert(uuid, sender);
    }

    pub fn unregister_connection(&self, uuid: &str) {
        self.mod_connections.remove(uuid);
    }

    pub fn get_sender(&self, uuid: &str) -> Option<ModSender> {
        self.mod_connections.get(uuid).map(|s| s.clone())
    }
}
