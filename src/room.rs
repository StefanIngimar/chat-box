use crate::client::Client;
use dashmap::DashMap;
use std::sync::Arc;
use warp::ws::Message;

pub type Rooms = Arc<DashMap<String, DashMap<usize, Client>>>;

pub fn broadcast_to_room(rooms: &Rooms, room_id: &str, sender_id: usize, text: &str) {
    if let Some(room) = rooms.get(room_id) {
        for entry in room.iter() {
            if entry.id != sender_id {
                let _ = entry.sender.send(Message::text(text));
            }
        }
    }
}
