use dashmap::DashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use warp::Filter;
mod client;
mod ws_handler;
use client::Client;

#[tokio::main]
async fn main() {
    let clients: Arc<DashMap<usize, Client>> = Arc::new(DashMap::new());
    let next_id = Arc::new(AtomicUsize::new(1));

    let ws_route = warp::path("ws")
        .and(warp::ws())
        .map(move |ws: warp::ws::Ws| {
            let clients = clients.clone();
            let id = next_id.fetch_add(1, Ordering::SeqCst);
            ws.on_upgrade(move |websocket| ws_handler::handle_connection(websocket, clients, id))
        });
    // let index_route = warp::path::end().and(warp::fs::file("./static/index.html"));
    let static_files = warp::fs::dir("./static");

    let routes = static_files.or(ws_route);
    warp::serve(routes).run(([127, 0, 0, 1], 8080)).await;
}
