struct Client {
    id: usize,
    active: bool,
    username: String,
    sender: mpsc::UnboundedSender<Message>,
}

fn build_client(id: usize, username: String) -> User {
    Client {
        id: id,
        active: true,
        username: username,
    }
}
