mod args;
mod handlers;
mod models;
mod state;
mod subscriber;

use crate::args::Args;
use crate::handlers::handle_connection;
use crate::models::{UserQuery, Claims};
use crate::state::AppState;
use crate::subscriber::subscribe_to_region_messages;

use clap::Parser;
use dashmap::DashMap;
use std::sync::Arc;
use warp::Filter;
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};

#[tokio::main]
async fn main() {
    // Initialize logger
    env_logger::init();

    // Parse command line arguments
    let args = Args::parse();

    println!("Starting WebSocket Server in Region: {}", args.region);
    println!("Listening on port: {}", args.port);

    // Connect to Redis
    let redis_client =
        redis::Client::open(args.redis_url.clone()).expect("Invalid Redis URL");
    let redis_con = redis_client
        .get_multiplexed_async_connection()
        .await
        .expect("Failed to connect to Redis");

    // Shared application state
    let state = Arc::new(AppState {
        local_clients: DashMap::new(),
        region: args.region.clone(),
        redis_con,
    });

    // Start Redis subscriber for inter-region messages
    let state_for_sub = state.clone();
    let redis_url_for_sub = args.redis_url.clone();
    tokio::spawn(async move {
        subscribe_to_region_messages(state_for_sub, redis_url_for_sub).await;
    });

    // Warp filters
    let state_filter = warp::any().map(move || state.clone());

    // JWT Authentication filter: extracts user_id from token
    let jwt_secret = args.jwt_secret.clone();
    let auth_filter = warp::query::<UserQuery>()
        .map(move |q: UserQuery| (q.token, jwt_secret.clone()))
        .and_then(|(token, secret): (String, String)| async move {
            let key = DecodingKey::from_secret(secret.as_bytes());
            let validation = Validation::new(Algorithm::HS256);

            match decode::<Claims>(&token, &key, &validation) {
                Ok(token_data) => Ok::<_, warp::Rejection>(token_data.claims.sub),
                Err(_) => Err(warp::reject::not_found()),
            }
        });

    // WebSocket route: /ws?token=JWT
    let ws_route = warp::path("ws")
        .and(warp::ws())
        .and(auth_filter)
        .and(state_filter)
        .map(|ws: warp::ws::Ws, user_id: String, state: Arc<AppState>| {
            ws.on_upgrade(move |socket| handle_connection(socket, user_id, state))
        });

    // Start server (HTTP or HTTPS)
    let server = warp::serve(ws_route);

    if let (Some(cert), Some(key)) = (args.cert_path, args.key_path) {
        println!("Starting Secure WebSocket Server (WSS) on port: {}", args.port);
        server
            .tls()
            .cert_path(cert)
            .key_path(key)
            .run(([0, 0, 0, 0], args.port))
            .await;
    } else {
        println!("Starting WebSocket Server (WS) on port: {}", args.port);
        server.run(([0, 0, 0, 0], args.port)).await;
    }
}
