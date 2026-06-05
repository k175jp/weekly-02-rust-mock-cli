# weekly-02-rust-mock-cli

A lightweight, blazing-fast API Mock Server CLI built with Rust.

This project was created as part of my weekly development series.

## Features
 - **Instant Mocking**: Serve mock responses from a single JSON configuration file.
 - **Dynamic Routing**: Supports standard HTTP methods (GET, POST, PUT, DELETE).
 - **Real-time Logging**: Beautiful, color-coded access logs in your terminal.
 - **Zero Dependencies (Runtime)**: Compiles to a single binary for effortless distribution.

## Tech Stack
 - Rust
 - tokio (Asynchronous runtime)
 - axum (Web framework)
 - serde / serde_json (Serialization/Deserialization)
 - clap (Command-line argument parser)
 - colored / tracing (Terminal logging)

## Getting Started
### Prerequisites
Ensure you have Rust installed (via `rustup`).

### Run from Source
```bash
# Clone the repo and run with arguments
cargo run -- --file mock.json --port 8080
```

### Build Single Binary
```bash
cargo build --release
# The standalone binary will be generated at ./target/release/mockem
```

## Configuration Example (mock.json)
```json
[
  {
    "path": "/api/v1/users",
    "method": "GET",
    "response_type": "static",
    "status": 200,
    "delay_ms": 2000,
    "body": { "id": 1, "name": "Alice" }
  }
]
```

## Purpose
The goal of this project was to practice:
 - Rust's ownership model and type system in a practical CLI tool.
 - Asynchronous networking using tokio and axum.
 - Structuring CLI applications with clap.
 - File I/O and JSON parsing with serde.
 - Compiling and distributing single-binary applications.