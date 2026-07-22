use crate::client::{Client, build_client};
use dashmap::DashMap;
use futures_util::{SinkExt, StreamExt};
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, mpsc};
use warp::ws::{Message, WebSocket};

pub async fn handle_connection(ws: WebSocket, clients: Arc<DashMap<usize, Client>>, id: usize) {
    let (mut ws_sender, mut ws_receiver) = ws.split();

    let username = match ws_receiver.next().await {
        Some(Ok(msg)) if msg.to_str().is_ok() => msg.to_str().unwrap().to_string(),
        _ => return,
    };

    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    let client = build_client(id, username.clone(), tx);
    clients.insert(id, client);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(msg).await.is_err() {
                break;
            }
        }
    });
    while let Some(result) = ws_receiver.next().await {
        match result {
            Ok(message) => {
                if let Ok(text) = message.to_str() {
                    for entry in clients.iter() {
                        if entry.id != id {
                            let _ = entry
                                .sender
                                .send(Message::text(format!("{username}: {text}")));
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }
    clients.remove(&id);
}
