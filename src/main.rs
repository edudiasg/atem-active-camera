use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{routing::get, Json, Router};
use serde::Serialize;
use tokio::task;
use atem_rs::client::AtemClient;
use atem_rs::protocol::state::AtemState;

const ATEM_IP: &str = "192.168.0.1";

#[derive(Serialize)]
struct Status {
    program_input: u16,
}

#[tokio::main]
async fn main() {
    let shared_state = Arc::new(Mutex::new(0u16));

    // Background task to read ATEM
    {
        let shared_state = shared_state.clone();
        task::spawn(async move {
            let mut client = AtemClient::connect((ATEM_IP, 9910))
                .await
                .expect("Failed to connect to ATEM");

            loop {
                let state: AtemState = client.state().clone();

                let program = state
                    .video
                    .mix_effects
                    .get(&0)
                    .and_then(|me| me.program_input)
                    .unwrap_or(0);

                *shared_state.lock().unwrap() = program;

                tokio::time::sleep(Duration::from_millis(300)).await;
            }
        });
    }

    // HTTP routes
    let app = Router::new()
        .route("/", get(|| async {
            let html = tokio::fs::read_to_string("index.html").await.unwrap_or_else(|_| "<h1>Error loading page</h1>".to_string());
            axum::response::Html(html)
        }))
        .route(
            "/status",
            get({
                let shared_state = shared_state.clone();
                move || async move {
                    let program = *shared_state.lock().unwrap();
                    Json(Status { program_input: program })
                }
            }),
        );

    println!("Server running at http://0.0.0.0:3000");
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}