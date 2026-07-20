use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use warp::Filter;

mod ws_handler;

#[tokio::main]
async fn main() {
    let tx = Arc::new(Mutex::new(broadcast::channel(100).0));
    let tx_ws = tx.clone();
    let ws_route = warp::path("ws")
        .and(warp::ws())
        .map(move |ws: warp::ws::Ws| {
            let tx = tx_ws.clone();
            ws.on_upgrade(move |websocket| ws_handler::handle_connection(websocket, tx))
        });
    // let index_route = warp::path::end().and(warp::fs::file("./static/index.html"));
    let static_files = warp::fs::dir("./static");

    let routes = static_files.or(ws_route);
    warp::serve(routes).run(([127, 0, 0, 1], 8080)).await;
}
