use serde::{Deserialize, Serialize};

/// Incoming message from client
#[derive(Serialize, Deserialize, Debug)]
pub struct IncomingChatMessage {
    pub to_user_id: String,
    pub content: String,
}

/// Message used internally and sent to receiver
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChatMessage {
    pub from_user_id: String,
    pub to_user_id: String,
    pub content: String,
}

/// Inter-region routed message
#[derive(Serialize, Deserialize, Debug)]
pub struct RoutedMessage {
    pub target_user_id: String,
    pub payload: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

#[derive(Deserialize)]
pub struct UserQuery {
    pub token: String,
}
