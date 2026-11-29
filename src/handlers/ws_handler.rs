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
use tokio::sync::mpsc;
use crate::{
    constants::{HEARTBEAT_INTERVAL, HEARTBEAT_TIMEOUT},
    models::player::Player,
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
        loop {
            ticker.tick().await;
            if !pong_flag.swap(false, Ordering::Relaxed) {
                tracing::warn!("heartbeat timeout, dropping connection");
                break;
            }
            if heartbeat_tx.send(Message::Text("ping".into())).is_err() {
                break;
            }
            tokio::time::sleep(HEARTBEAT_TIMEOUT).await;
            if !pong_flag.load(Ordering::Relaxed) {
                tracing::warn!("no pong received after timeout, dropping connection");
                break;
            }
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

    while let Some(result) = stream.next().await {
        match result {
            Ok(Message::Text(text)) => {
                match serde_json::from_str::<InboundMessage>(&text) {
                    Ok(InboundMessage::StateUpdate { uuid, player_name, state: game_state }) => {
                        if uuid_is_offline(&uuid) {
                            tracing::warn!(uuid, "offline-mode UUID detected (v3), player may not be unique");
                        }
                        if registered_uuid.as_deref() != Some(uuid.as_str()) {
                            if let Some(old) = registered_uuid.take() {
                                state.unregister_connection(&old);
                            }
                            state.register_connection(uuid.clone(), tx.clone());
                            registered_uuid = Some(uuid.clone());
                        }
                        state.upsert_player(Player {
                            uuid,
                            name: player_name,
                            game_state,
                        });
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
        tracing::info!(uuid, "mod disconnected, player removed");
    }
}

fn uuid_is_offline(uuid: &str) -> bool {
    uuid.chars().nth(14) == Some('3')
}
