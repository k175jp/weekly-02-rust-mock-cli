use axum::{
    body::Body,
    extract::{State, Request},
    http::{StatusCode, HeaderValue, header},
    response::{IntoResponse, Response},
    routing::any,
    Router,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "mock.json")]
    file: String,

    #[arg(short, long, default_value_t = 8080)]
    port: u16,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct MockRoute {
    path: String,
    method: String,
    status: u16,
    response_type: String, // "static" or "echo"
    delay_ms: Option<u64>,
    body: Option<serde_json::Value>,
}

struct AppState {
    routes: Vec<MockRoute>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    println!("--- Mock Server Starting ---");
    println!("Target File: {}", args.file);
    println!("Listen Port: {}", args.port);

    let file = match File::open(&args.file) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error: Cannot open file '{}': {}", args.file, e);
            return;
        }
    };
    let reader = BufReader::new(file);

    let routes: Vec<MockRoute> = match serde_json::from_reader(reader) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: Failed to parse JSON: {}", e);
            return;
        }
    };

    println!("\n--- Loaded Routes ---");
    for route in &routes {
        println!(
            "[{}] {} -> Type: {}, Status: {}",
            route.method, route.path, route.response_type, route.status
        );
    }
    println!("---------------------\n");

    let shared_state = Arc::new(AppState { routes });

    let app = Router::new()
        .fallback(any(handle_mock))
        .with_state(shared_state);

    let addr = format!("0.0.0.0:{}", args.port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("\n🚀 Mock server running on http://localhost:{}", args.port);
    println!("Press Ctrl+C to stop\n");

    axum::serve(listener, app).await.unwrap();
}

async fn handle_mock(
    State(state): State<Arc<AppState>>,
    req: Request,
) -> impl IntoResponse {
    let path = req.uri().path().to_string();
    let method = req.method().to_string();

    if method.to_uppercase() == "OPTIONS" {
        return Response::builder()
            .status(StatusCode::OK)
            .header("Access-Control-Allow-Origin", "*")
            .header("Access-Control-Allow-Methods", "GET, POST, PUT, DELETE, OPTIONS")
            .header("Access-Control-Allow-Headers", "*")
            .body(Body::empty())
            .unwrap();
    }

    let matched_route = state.routes.iter().find(|r| r.path == path && r.method.to_uppercase() == method.to_uppercase());

    match matched_route {
        Some(route) => {

            if let Some(delay) = route.delay_ms {
                if delay > 0 {
                    println!("[LOG] ⏳ Delaying response for {}ms...", delay);
                    tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                }
            }
            let status = StatusCode::from_u16(route.status).unwrap_or(StatusCode::OK);
            println!("[LOG] {} {} -> Matched ({})", method, path, route.response_type);

            let mut response = if route.response_type == "echo" {
                let body_bytes = axum::body::to_bytes(req.into_body(), usize::MAX).await.unwrap();

                Response::builder()
                    .status(status)
                    .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))
                    .body(Body::from(body_bytes))
                    .unwrap()
            } else {
                let res_body = match &route.body {
                    Some(json_val) => serde_json::to_string(json_val).unwrap(),
                    None => "".to_string(),
                };

                Response::builder()
                    .status(status)
                    .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))
                    .body(Body::from(res_body))
                    .unwrap()
            };

            response.headers_mut().insert("Access-Control-Allow-Origin", HeaderValue::from_static("*"));
            response.headers_mut().insert("Access-Control-Allow-Methods", HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"));
            response.headers_mut().insert("Access-Control-Allow-Headers", HeaderValue::from_static("*"));

            response
        }
        None => {
            println!("[LOG] {} {} -> 404 Not Found", method, path);
            Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))
                .header("Access-Control-Allow-Origin", "*")
                .body(Body::from(r#"{"error": "Mock route not found"}"#))
                .unwrap()
        }
    }
}