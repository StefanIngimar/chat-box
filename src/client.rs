use tokio::sync::mpsc;
// use tokio::sync::mpsc::UnboundedSender;
use warp::ws::Message;

pub struct Client {
    pub id: usize,
    pub active: bool,
    pub username: String,
    pub sender: mpsc::UnboundedSender<Message>,
}

pub fn build_client(id: usize, username: String, sender: mpsc::UnboundedSender<Message>) -> Client {
    Client {
        id: id,
        active: true,
        username: username,
        sender: sender,
    }
}
