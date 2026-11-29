use axum::{
    extract::{
        ws::{Message, WebSocket},
        State, WebSocketUpgrade,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Instant;
use tokio::sync::mpsc;
use crate::{
    constants::{HEARTBEAT_INTERVAL, HEARTBEAT_TIMEOUT},
    db::{chat_repo, player_repo},
    models::{game_state::GameState, player::Player},
    state::SharedState,
    ws::message::InboundMessage,
};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: SharedState) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

    let pong_received = Arc::new(AtomicBool::new(true));
    let pong_flag = pong_received.clone();
    let heartbeat_tx = tx.clone();

    let heartbeat = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(HEARTBEAT_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        ticker.tick().await;
        loop {
            if heartbeat_tx.send(Message::Text("ping".into())).is_err() {
                break;
            }
            pong_flag.store(false, Ordering::Relaxed);
            tokio::time::sleep(HEARTBEAT_TIMEOUT).await;
            if !pong_flag.load(Ordering::Relaxed) {
                tracing::warn!("no pong received, dropping connection");
                break;
            }
            ticker.tick().await;
        }
    });

    let forward = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sink.send(msg).await.is_err() {
                break;
            }
        }
    });

    let mut registered_uuid: Option<String> = None;
    let mut connected_at: Option<Instant> = None;

    while let Some(result) = stream.next().await {
        match result {
            Ok(Message::Text(text)) => {
                match serde_json::from_str::<InboundMessage>(&text) {
                    Ok(InboundMessage::StateUpdate { uuid, player_name, state: game_state }) => {
                        if uuid_is_offline(&uuid) {
                            tracing::warn!(uuid, "offline-mode UUID detected (v3)");
                        }
                        if registered_uuid.as_deref() != Some(uuid.as_str()) {
                            if let Some(old) = registered_uuid.take() {
                                state.unregister_connection(&old);
                            }
                            state.register_connection(uuid.clone(), tx.clone());
                            registered_uuid = Some(uuid.clone());
                            connected_at = Some(Instant::now());
                        }

                        let (last_server_ip, last_server_port) = match &game_state {
                            GameState::Multiplayer { ip, port, .. } => {
                                (Some(ip.clone()), Some(*port as i32))
                            }
                            _ => (None, None),
                        };

                        let db = state.db.clone();
                        let uuid_clone = uuid.clone();
                        let name_clone = player_name.clone();

                        tokio::spawn(async move {
                            if let Err(e) = player_repo::upsert(
                                &db,
                                &uuid_clone,
                                &name_clone,
                                last_server_ip.as_deref(),
                                last_server_port,
                            ).await {
                                tracing::warn!("db upsert failed: {}", e);
                            }
                        });

                        state.upsert_player(Player {
                            uuid,
                            name: player_name,
                            game_state,
                            connected_at: connected_at.unwrap_or_else(Instant::now),
                            inventory: vec![],
                        });

                        state.broadcast_players_to_web();
                    }
                    Ok(InboundMessage::InventorySnapshot { uuid, items }) => {
                        state.update_inventory(&uuid, items);
                        state.broadcast_players_to_web();
                    }
                    Ok(InboundMessage::ChatSent { kind, content }) => {
                        if let Some(uuid) = &registered_uuid {
                            let db = state.db.clone();
                            let uuid_clone = uuid.clone();
                            tokio::spawn(async move {
                                if let Err(e) = chat_repo::insert(&db, &uuid_clone, &kind, &content).await {
                                    tracing::warn!("chat insert failed: {}", e);
                                }
                            });
                        }
                    }
                    Ok(InboundMessage::Pong) => {
                        pong_received.store(true, Ordering::Relaxed);
                    }
                    Err(_) => {
                        tracing::warn!("received unparseable message, ignoring");
                    }
                }
            }
            Ok(Message::Close(_)) | Err(_) => break,
            _ => {}
        }
    }

    heartbeat.abort();
    forward.abort();

    if let Some(uuid) = registered_uuid {
        state.unregister_connection(&uuid);
        state.remove_player(&uuid);
        state.broadcast_players_to_web();
        tracing::info!(uuid, "mod disconnected, player removed");
    }
}

fn uuid_is_offline(uuid: &str) -> bool {
    uuid.chars().nth(14) == Some('3')
}
