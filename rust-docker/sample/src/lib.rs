use axum::{routing::get, Json, Router};
use serde::Serialize;

#[derive(Serialize)]
pub struct Health {
    pub status: &'static str,
}

#[derive(Serialize)]
pub struct Message {
    pub message: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn root() -> Json<Message> {
    Json(Message {
        message: "hello from sample-api",
    })
}

pub fn app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}
