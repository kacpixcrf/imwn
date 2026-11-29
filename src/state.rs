use axum::extract::ws::Message;
use dashmap::DashMap;
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Instant;
use crate::constants::{RATE_LIMIT_MAX_REQUESTS, RATE_LIMIT_WINDOW};
use crate::models::player::Player;

pub type SharedState = Arc<AppState>;
pub type ModSender = tokio::sync::mpsc::UnboundedSender<Message>;

pub struct AppState {
    pub players: DashMap<String, Player>,
    pub mod_connections: DashMap<String, ModSender>,
    pub rate_limits: DashMap<String, (Instant, u32)>,
    pub db: PgPool,
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        Self {
            players: DashMap::new(),
            mod_connections: DashMap::new(),
            rate_limits: DashMap::new(),
            db,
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

    pub fn get_player(&self, uuid: &str) -> Option<Player> {
        self.players.get(uuid).map(|entry| entry.value().clone())
    }

    pub fn players_by_name(&self, name: &str) -> Vec<Player> {
        self.players
            .iter()
            .filter(|entry| entry.value().name == name)
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn all_connected_uuids(&self) -> Vec<String> {
        self.mod_connections
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    }

    pub fn register_connection(&self, uuid: String, sender: ModSender) {
        self.mod_connections.insert(uuid, sender);
    }

    pub fn unregister_connection(&self, uuid: &str) {
        self.mod_connections.remove(uuid);
        self.rate_limits.remove(uuid);
    }

    pub fn get_sender(&self, uuid: &str) -> Option<ModSender> {
        self.mod_connections.get(uuid).map(|s| s.clone())
    }

    pub fn check_rate_limit(&self, uuid: &str) -> bool {
        let now = Instant::now();
        let mut entry = self.rate_limits
            .entry(uuid.to_string())
            .or_insert((now, 0));

        if now.duration_since(entry.0) >= RATE_LIMIT_WINDOW {
            entry.0 = now;
            entry.1 = 1;
            true
        } else if entry.1 < RATE_LIMIT_MAX_REQUESTS {
            entry.1 += 1;
            true
        } else {
            false
        }
    }
}
