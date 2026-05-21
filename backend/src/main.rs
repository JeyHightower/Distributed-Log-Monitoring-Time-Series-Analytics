mod rules;

use axum::{ Router, Json, routing::{post, get}};
use axum::extract::State;
use axum::http::Method;
use tower_http::cors::{CorsLayer, Any};
use shared::{LogEntry, LogSeverity};
use std::sync::{Arc, Mutex};
use rules::AlertRule;


pub struct AppState {
    pub logs: Mutex<Vec<LogEntry>>,
    pub rule: AlertRule
}

async fn process_log(State(app_state): State<Arc<AppState>>,Json(entry): Json<LogEntry>) -> Json<serde_json::Value> {
    let mut db_list = app_state.logs.lock().unwrap();
    app_state.rule.validate(&entry);
    db_list.push(entry.clone());

    println!("Log saved to memory! Current total logs: {}", db_list.len()); 
    Json(serde_json::json!({"status": "received"}))
}


async fn get_logs(State(app_state): State<Arc<AppState>>) -> Json<Vec<LogEntry>> {
    let db_list = app_state.logs.lock().unwrap();
    Json(db_list.clone())
}



#[tokio::main]
async fn main(){
    let startup_rule = rules::AlertRule::new(
        String::from("critical"), 
        String::from("severity"), 
        LogSeverity::Critical,
    );

    let shared_state = Arc::new(AppState {
        logs: Mutex::new(Vec::new()),
        rule: startup_rule,
    });

    let cors = CorsLayer::new()
        .allow_origin("http://127.0.0.1:8080".parse::<axum::http::HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);


    let app = Router::new()
        .route("/process", post(process_log))
        .route("/logs", get(get_logs))
        .layer(cors)
        .with_state(shared_state);

 

    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000").await.unwrap();
    println!("listening on port 4000");
    axum::serve(listener, app).await.unwrap();
} 

