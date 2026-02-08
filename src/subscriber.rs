use crate::models::RoutedMessage;
use crate::state::AppState;
use futures::StreamExt;
use std::sync::Arc;
use warp::ws::Message;

/// Background task: Listens for messages destined for the current region
pub async fn subscribe_to_region_messages(state: Arc<AppState>, redis_url: String) {
    let client = redis::Client::open(redis_url).unwrap();

    // Create an async connection and convert it to pubsub
    let mut pubsub = client.get_async_pubsub().await.unwrap();

    let channel = format!("region:{}", state.region);
    pubsub.subscribe(&channel).await.unwrap();
    println!("Subscribed to inter-region channel: {}", channel);

    let mut stream = pubsub.on_message();

    while let Some(msg) = stream.next().await {
        println!("Subscriber received a message from Redis");
        let payload: String = match msg.get_payload::<String>() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Error getting payload from Redis: {}", e);
                continue;
            }
        };

        match serde_json::from_str::<RoutedMessage>(&payload) {
            Ok(routed_msg) => {
                if let Some(tx) = state.local_clients.get(&routed_msg.target_user_id) {
                    let _ = tx.send(Message::text(routed_msg.payload));
                } else {
                    println!("User {} not connected locally", routed_msg.target_user_id);
                }
            }
            Err(e) => eprintln!("Failed to deserialize routed message: {}", e),
        }
    }
}
