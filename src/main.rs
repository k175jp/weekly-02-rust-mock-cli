use axum::{
    body::Body,
    extract::{State, Request},
    http::{StatusCode, HeaderValue, header},
    response::{IntoResponse, Response},
    routing::any,
    Router,
};
use clap::Parser;
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use uuid::Uuid;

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
    queries: Option<HashMap<String, String>>,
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

    let file = File::open(&args.file).expect("Failed to open file");
    let reader = BufReader::new(file);
    let routes: Vec<MockRoute> = serde_json::from_reader(reader).expect("Failed to parse JSON");

    println!("\n--- Loaded Routes ---");
    for route in &routes {
        println!("[{}] {} -> Type: {}, Status: {}", route.method, route.path, route.response_type, route.status);
    }
    println!("---------------------\n");

    let shared_state = Arc::new(AppState { routes });
    let app = Router::new().fallback(any(handle_mock)).with_state(shared_state);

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

    let req_queries: HashMap<String, String> = req
        .uri()
        .query()
        .map(|v| url::form_urlencoded::parse(v.as_bytes()).into_owned().collect())
        .unwrap_or_default();

    let matched_route = state.routes.iter().find(|r| {
        let path_match = r.path == path && r.method.to_uppercase() == method.to_uppercase();
        if !path_match { return false; }

        if let Some(route_queries) = &r.queries {
            route_queries.iter().all(|(k, v)| req_queries.get(k) == Some(v))
        } else {
            req_queries.is_empty()
        }
    });

    match matched_route {
        Some(route) => {
            if let Some(delay) = route.delay_ms {
                if delay > 0 {
                    println!("[LOG] ⏳ Delaying response for {}ms...", delay);
                    tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                }
            }
            let status = StatusCode::from_u16(route.status).unwrap_or(StatusCode::OK);
            println!("[LOG] {} {} (Query: {:?}) -> Matched", method, path, req_queries);

            let mut response = if route.response_type == "echo" {
                let body_bytes = axum::body::to_bytes(req.into_body(), usize::MAX).await.unwrap();

                Response::builder()
                    .status(status)
                    .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))
                    .body(Body::from(body_bytes))
                    .unwrap()
            } else {
                let res_body = match &route.body {
                    Some(json_val) => {
                        let mut body_str = serde_json::to_string(json_val).unwrap();

                        if body_str.contains("{{uuid}}") {
                            body_str = body_str.replace("{{uuid}}", &Uuid::new_v4().to_string());
                        }

                        if body_str.contains("{{random_id}}") {
                            let random_num: u32 = rand::rng().random_range(100000..999999);
                            body_str = body_str.replace("{{random_id}}", &random_num.to_string());
                        }
                        body_str
                    }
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