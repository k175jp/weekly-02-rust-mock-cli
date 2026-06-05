use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;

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
    body: Option<serde_json::Value>,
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
}