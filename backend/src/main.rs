use axum::{
    routing::get,
    response::Json,
    Router
};
use serde_json::{json, Value};

#[tokio::main]
async fn main() {
    
    let app = Router::new()
        .route("/api/status", get(status_handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("Rust backend engine running on http://127.0.0.1:8080");
    
    axum::serve(listener, app).await.unwrap();
}

async fn status_handler() -> Json<Value> {
    Json(json!({ "status": "online" }))
}