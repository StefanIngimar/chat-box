use dashmap::DashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use warp::Filter;
mod client;
mod ws_handler;
use room::Rooms;
mod room;

#[tokio::main]
async fn main() {
    let rooms: Rooms = Arc::new(DashMap::new());
    let next_id = Arc::new(AtomicUsize::new(1));

    let ws_route =
        warp::path!("ws" / String)
            .and(warp::ws())
            .map(move |room_id: String, ws: warp::ws::Ws| {
                let rooms = rooms.clone();
                let id = next_id.fetch_add(1, Ordering::SeqCst);
                ws.on_upgrade(move |websocket| {
                    ws_handler::handle_connection(websocket, rooms, room_id, id)
                })
            });

    let static_files = warp::fs::dir("./static");
    let routes = static_files.or(ws_route);
    warp::serve(routes).run(([127, 0, 0, 1], 8080)).await;
}
