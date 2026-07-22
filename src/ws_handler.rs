use crate::client::{Client, build_client};
use crate::room::{Rooms, broadcast_to_room};
use dashmap::DashMap;
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::mpsc;
use warp::ws::{Message, WebSocket};

pub async fn handle_connection(ws: WebSocket, rooms: Rooms, room_id: String, id: usize) {
    let (mut ws_sender, mut ws_receiver) = ws.split();

    let username = match ws_receiver.next().await {
        Some(Ok(msg)) if msg.to_str().is_ok() => msg.to_str().unwrap().to_string(),
        _ => return,
    };

    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    let client = build_client(id, username.clone(), tx);
    // clients.insert(id, client);
    rooms.entry(room_id.clone()).or_insert_with(DashMap::new);
    if let Some(room) = rooms.get(&room_id) {
        room.insert(id, client);
    }

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    broadcast_to_room(&rooms, &room_id, id, &format!("{username} joined the room"));

    while let Some(result) = ws_receiver.next().await {
        match result {
            Ok(message) => {
                if let Ok(text) = message.to_str() {
                    broadcast_to_room(&rooms, &room_id, id, &format!("{username}: {text}"));
                }
            }
            Err(_) => break,
        }
    }

    // cleanup on disconnect
    if let Some(room) = rooms.get(&room_id) {
        room.remove(&id);
    }
    broadcast_to_room(&rooms, &room_id, id, &format!("{username} left the room"));
}
