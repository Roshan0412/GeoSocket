use dashmap::DashMap;
use tokio::sync::mpsc;
use warp::ws::Message;

pub type ClientSender = mpsc::UnboundedSender<Message>;

/// Global state to hold local connections
pub struct AppState {
    /// Map of UserID -> WebSocket Sender
    pub local_clients: DashMap<String, ClientSender>,
    /// Current region name
    pub region: String,
    /// Shared multiplexed Redis connection
    pub redis_con: redis::aio::MultiplexedConnection,
}
