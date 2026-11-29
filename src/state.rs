use axum::extract::ws::Message;
use dashmap::DashMap;
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use crate::constants::{RATE_LIMIT_MAX_REQUESTS, RATE_LIMIT_WINDOW};
use crate::models::game_state::GameState;
use crate::models::player::Player;
use crate::ws::message::InventoryItem;

pub type SharedState = Arc<AppState>;
pub type ModSender = tokio::sync::mpsc::UnboundedSender<Message>;

pub struct AppState {
    pub players: DashMap<String, Player>,
    pub mod_connections: DashMap<String, ModSender>,
    pub web_connections: DashMap<u64, ModSender>,
    pub rate_limits: DashMap<String, (Instant, u32)>,
    pub db: PgPool,
    web_id_counter: AtomicU64,
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        Self {
            players: DashMap::new(),
            mod_connections: DashMap::new(),
            web_connections: DashMap::new(),
            rate_limits: DashMap::new(),
            db,
            web_id_counter: AtomicU64::new(0),
        }
    }

    pub fn upsert_player(&self, mut player: Player) {
        if let Some(existing) = self.players.get(&player.uuid) {
            player.connected_at = existing.connected_at;
            if player.inventory.is_empty() {
                player.inventory = existing.inventory.clone();
            }
        }
        self.players.insert(player.uuid.clone(), player);
    }

    pub fn update_inventory(&self, uuid: &str, items: Vec<InventoryItem>) {
        if let Some(mut entry) = self.players.get_mut(uuid) {
            entry.inventory = items;
        }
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

    pub fn register_web_connection(&self, sender: ModSender) -> u64 {
        let id = self.web_id_counter.fetch_add(1, Ordering::Relaxed);
        self.web_connections.insert(id, sender);
        id
    }

    pub fn unregister_web_connection(&self, id: u64) {
        self.web_connections.remove(&id);
    }

    pub fn broadcast_players_to_web(&self) {
        if self.web_connections.is_empty() {
            return;
        }
        let players: Vec<serde_json::Value> = self.players.iter().map(|e| {
            let p = e.value();
            let online_seconds = p.connected_at.elapsed().as_secs();
            match &p.game_state {
                GameState::Menu => json!({
                    "uuid": p.uuid,
                    "name": p.name,
                    "state": "menu",
                    "online_seconds": online_seconds,
                    "inventory": p.inventory,
                }),
                GameState::Singleplayer { world, dimension, x, y, z, health, food } => json!({
                    "uuid": p.uuid,
                    "name": p.name,
                    "state": "singleplayer",
                    "world": world,
                    "dimension": dimension,
                    "x": x,
                    "y": y,
                    "z": z,
                    "health": health,
                    "food": food,
                    "online_seconds": online_seconds,
                    "inventory": p.inventory,
                }),
                GameState::Multiplayer { ip, port, dimension, x, y, z, health, food } => json!({
                    "uuid": p.uuid,
                    "name": p.name,
                    "state": "on_server",
                    "ip": ip,
                    "port": port,
                    "dimension": dimension,
                    "x": x,
                    "y": y,
                    "z": z,
                    "health": health,
                    "food": food,
                    "online_seconds": online_seconds,
                    "inventory": p.inventory,
                }),
            }
        }).collect();
        let payload = match serde_json::to_string(&json!({ "type": "players", "data": players })) {
            Ok(s) => s,
            Err(_) => return,
        };
        let msg = Message::Text(payload.into());
        self.web_connections.retain(|_, sender| sender.send(msg.clone()).is_ok());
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
