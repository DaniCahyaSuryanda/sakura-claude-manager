use crate::config::get_port;
use crate::pty_manager::PtyManager;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{HeaderMap, StatusCode},
    response::Response,
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct WsQuery {
    pub id: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "t")]
pub enum ClientWsMsg {
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "in")]
    Input { d: String },
    #[serde(rename = "resize")]
    Resize { cols: u16, rows: u16 },
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<WsQuery>,
    headers: HeaderMap,
    State(pty_manager): State<PtyManager>,
) -> Result<Response, StatusCode> {
    let id = match query.id {
        Some(id) if !id.is_empty() => id,
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    let session = match pty_manager.get_session(&id).await {
        Some(s) => s,
        None => return Err(StatusCode::NOT_FOUND),
    };

    // Validate origin
    let port = get_port();
    let expected_1 = format!("127.0.0.1:{}", port);
    let expected_2 = format!("localhost:{}", port);

    if let Some(origin_val) = headers.get("origin").and_then(|v| v.to_str().ok()) {
        if let Ok(url) = url::Url::parse(origin_val) {
            if let Some(host) = url.host_str() {
                let url_port = url.port().unwrap_or(80);
                let host_port = format!("{}:{}", host, url_port);
                if host_port != expected_1 && host_port != expected_2 {
                    return Err(StatusCode::FORBIDDEN);
                }
            }
        }
    }

    Ok(ws.on_upgrade(move |socket| handle_socket(socket, session, pty_manager, id)))
}

async fn handle_socket(
    socket: WebSocket,
    session: Arc<crate::pty_manager::PtySession>,
    pty_manager: PtyManager,
    id: String,
) {
    let (mut sender, mut receiver) = socket.split();

    // 1. Replay current buffer snapshot to newly attached client.
    //    Terminal di-clear dulu supaya sisa escape sequence dari lebar kolom lama
    //    tidak menumpuk di atas state baru.
    {
        let initial_buf = session.buf.read().map(|b| b.clone()).unwrap_or_default();
        let mut out = String::from("\x1b[2J\x1b[H");
        out.push_str(&String::from_utf8_lossy(&initial_buf));
        if sender.send(Message::Text(out)).await.is_err() {
            return;
        }
    }

    // Paksa aplikasi TUI (Claude Code / Ink) melakukan repaint penuh, karena
    // byte stream lama bisa berasal dari lebar kolom yang berbeda.
    {
        let mgr = pty_manager.clone();
        let id_nudge = id.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
            if let Some(s) = mgr.get_session(&id_nudge).await {
                let (cols, rows) = s.last_size.lock().map(|g| *g).unwrap_or((120, 30));
                let _ = mgr.resize(&id_nudge, cols.saturating_sub(1).max(20), rows).await;
                let _ = mgr.resize(&id_nudge, cols, rows).await;
            }
        });
    }

    let mut broadcast_rx = session.broadcast_tx.subscribe();

    // Task A: Forward PTY output to WS client
    let mut send_task = tokio::spawn(async move {
        loop {
            match broadcast_rx.recv().await {
                Ok(chunk) => {
                    let text = String::from_utf8_lossy(&chunk).into_owned();
                    if sender.send(Message::Text(text)).await.is_err() {
                        break;
                    }
                }
                // Client tertinggal: lewati chunk lama, jangan tutup koneksi.
                // Menutup koneksi memicu reconnect + replay buffer = layar rusak.
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Task B: Handle incoming client messages
    let id_clone = id.clone();
    let pty_clone = pty_manager.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(client_msg) = serde_json::from_str::<ClientWsMsg>(&text) {
                        match client_msg {
                            ClientWsMsg::Ping => {
                                // Handled in send or loop; ping response can be sent directly
                            }
                            ClientWsMsg::Input { d } => {
                                let _ = pty_clone.write_in(&id_clone, &d).await;
                            }
                            ClientWsMsg::Resize { cols, rows } => {
                                let _ = pty_clone.resize(&id_clone, cols, rows).await;
                            }
                        }
                    } else if text.trim() == "{\"t\":\"ping\"}" {
                        // Keep-alive ping from client
                    }
                }
                Message::Binary(data) => {
                    if let Ok(text) = std::str::from_utf8(&data) {
                        if let Ok(client_msg) = serde_json::from_str::<ClientWsMsg>(text) {
                            match client_msg {
                                ClientWsMsg::Ping => {}
                                ClientWsMsg::Input { d } => {
                                    let _ = pty_clone.write_in(&id_clone, &d).await;
                                }
                                ClientWsMsg::Resize { cols, rows } => {
                                    let _ = pty_clone.resize(&id_clone, cols, rows).await;
                                }
                            }
                        }
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    // If either task finishes, cancel the other
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };
}
