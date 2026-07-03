use axum::{
    routing::get,
    response::Json,
    Router
};
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};
use serde::Serialize;

#[derive(Serialize)]
struct Project {
    title: String,
    description: String,
    tech_stack: Vec<String>,
    repo_link: String,
}

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_origin(Any);

    let app = Router::new()
        .route("/api/projects", get(project_handler))
        .route("/api/skills", get(skill_handler))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("Rust backend engine running on http://127.0.0.1:8080");
    
    axum::serve(listener, app).await.unwrap();
}

async fn skill_handler() -> Json<Vec<String>> {
    let my_skills = vec!["C/C++".to_string(), "Rust".to_string(), "Python".to_string(), "JavaScript".to_string()];
    Json(my_skills)
}

async fn project_handler() -> Json<Vec<Project>> {
    let my_projects = vec![
        Project {
            title: "Multi-threaded HTTP Server".to_string(),
            description: "A custom web server utilizing thread pools and task queues to handle concurrent requests.".to_string(),
            tech_stack: vec!["C++".to_string(), "POSIX Threads".to_string(), "Sockets".to_string()],
            repo_link: "https://github.com/raviasf".to_string(),
        },
        Project {
            title: "Kernel Storage Optimizer".to_string(),
            description: "Research and optimization proposals for read-only distributed file systems.".to_string(),
            tech_stack: vec!["C".to_string(), "Linux Kernel".to_string()],
            repo_link: "https://github.com/raviasf".to_string(),
        }
    ];
    Json(my_projects)
}