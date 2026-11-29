use axum::{
    extract::{
        ws::{Message, WebSocket},
        Query, State, WebSocketUpgrade,
    },
    response::Response,
};
use futures_util::StreamExt;
use serde::Deserialize;
use tokio::sync::mpsc;
use crate::state::SharedState;

#[derive(Deserialize)]
pub struct WsWebQuery {
    key: String,
}

pub async fn ws_web_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Query(params): Query<WsWebQuery>,
) -> Response {
    let authorized = params.key == api_key;
    ws.on_upgrade(move |socket| handle_web_socket(socket, state, authorized))
}

async fn handle_web_socket(socket: WebSocket, state: SharedState, authorized: bool) {
    if !authorized {
        return;
    }
    let (sink, mut stream) = socket.split();
    let (tx, rx) = mpsc::unbounded_channel::<Message>();
    let conn_id = state.register_web_connection(tx);

    state.broadcast_players_to_web();

    let forward = tokio::spawn(forward_messages(rx, sink));

    while let Some(result) = stream.next().await {
        match result {
            Ok(Message::Close(_)) | Err(_) => break,
            _ => {}
        }
    }

    forward.abort();
    state.unregister_web_connection(conn_id);
}

async fn forward_messages(
    mut rx: mpsc::UnboundedReceiver<Message>,
    mut sink: futures_util::stream::SplitSink<WebSocket, Message>,
) {
    use futures_util::SinkExt;
    while let Some(msg) = rx.recv().await {
        if sink.send(msg).await.is_err() {
            break;
        }
    }
}
