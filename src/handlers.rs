use crate::models::{ChatMessage, IncomingChatMessage, RoutedMessage};
use crate::state::AppState;
use futures::{SinkExt, StreamExt};
use redis::AsyncCommands;
use std::sync::Arc;
use tokio::sync::mpsc;
use warp::ws::{Message, WebSocket};

pub async fn handle_connection(ws: WebSocket, user_id: String, state: Arc<AppState>) {
    let (mut ws_tx, mut ws_rx) = ws.split();
    let (tx, mut rx) = mpsc::unbounded_channel();

    // Forward outgoing messages
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_tx.send(msg).await.is_err() {
                break;
            }
        }
    });

    // Register client
    state.local_clients.insert(user_id.clone(), tx);
    println!("User {} connected to {}", user_id, state.region);

    // Presence with TTL
    refresh_presence(&state, &user_id).await;

    let mut msg_count = 0;
    let mut last_check = std::time::Instant::now();

    while let Some(result) = ws_rx.next().await {
        // Rate limiting
        if last_check.elapsed().as_secs() >= 1 {
            msg_count = 0;
            last_check = std::time::Instant::now();
        }
        msg_count += 1;
        if msg_count > 10 {
            println!("Rate limit exceeded for {}", user_id);
            break;
        }

        match result {
            Ok(msg) => {
                if msg.is_ping() {
                    // Keep connection alive
                    let _ = state
                        .local_clients
                        .get(&user_id)
                        .unwrap()
                        .send(Message::pong(vec![]));
                    refresh_presence(&state, &user_id).await;
                    continue;
                }

                if let Ok(text) = msg.to_str() {
                    match serde_json::from_str::<IncomingChatMessage>(text) {
                        Ok(incoming) => {
                            let chat = ChatMessage {
                                from_user_id: user_id.clone(),
                                to_user_id: incoming.to_user_id,
                                content: incoming.content,
                            };
                            process_message(chat, &state).await;
                            refresh_presence(&state, &user_id).await;
                        }
                        Err(e) => {
                            eprintln!("Invalid JSON from {}: {}", user_id, e);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("WebSocket error {}: {}", user_id, e);
                break;
            }
        }
    }

    // Cleanup local client
    state.local_clients.remove(&user_id);
    println!("User {} disconnected", user_id);
}

/// Refresh presence TTL
async fn refresh_presence(state: &AppState, user_id: &str) {
    let mut conn = state.redis_con.clone();
    if let Err(e) = conn
        .set_ex::<_, _, ()>(
            format!("presence:{}", user_id),
            &state.region,
            30, // TTL seconds
        )
        .await
    {
        eprintln!("Error refreshing presence for {}: {}", user_id, e);
    }
}

/// Core Logic: Routing the message
async fn process_message(msg: ChatMessage, state: &Arc<AppState>) {
    // Local delivery
    if let Some(tx) = state.local_clients.get(&msg.to_user_id) {
        let json = serde_json::to_string(&msg).unwrap();
        let _ = tx.send(Message::text(json));
        return;
    }

    let mut conn = state.redis_con.clone();

    let region: Option<String> = match conn
        .get(format!("presence:{}", msg.to_user_id))
        .await {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Redis error checking presence: {}", e);
                None
            }
        };

    let Some(region) = region else {
        println!(
            "User {} offline or presence expired",
            msg.to_user_id
        );
        return;
    };

    let routed = RoutedMessage {
        target_user_id: msg.to_user_id.clone(),
        payload: serde_json::to_string(&msg).unwrap(),
    };

    let channel = format!("region:{}", region);
    println!("Publishing inter-region message to channel: {}", channel);
    if let Err(e) = conn
        .publish::<_, _, ()>(&channel, serde_json::to_string(&routed).unwrap())
        .await
    {
        eprintln!("Failed to publish to {}: {}", channel, e);
    }
}
