# weekly-02-rust-mock-cli

A lightweight, blazing-fast API Mock Server CLI built with Rust.

This project was created as part of my weekly development series.

## Features
- **Instant Mocking**: Serve mock responses from a single JSON configuration file.
 - **Dynamic Query Routing**: Supports routing differentiation based on query parameters (e.g., `?role=admin` vs `?role=guest`).
 - **Request Echoing**: Supports automated POST/PUT request body echoing (Request body to Response body).
 - **Response Delay Simulation**: Simulates network latency non-blocking-ly using `tokio::time::sleep`.
 - **CORS Enabled**: Automatically handles OPTIONS preflight requests and injects CORS headers (`*`) into all responses.
 - **Dynamic Data Generation**: Supports dynamic response templates using `{{uuid}}` and `{{random_id}}`.
 - **Real-time Logging**: Basic access logs printed instantly in your terminal.
 - **Zero Dependencies (Runtime)**: Compiles to a single binary for effortless distribution.

## Tech Stack
- Rust
 - tokio (Asynchronous runtime)
 - axum (Web framework)
 - serde / serde_json (Serialization/Deserialization)
 - clap (Command-line argument parser)
 - url / form_urlencoded (Query parameter parsing)
 - uuid / rand (Dynamic data generation)

## Getting Started
### Prerequisites
Ensure you have Rust installed (via `rustup`).

### Run from Source
```bash
# Run with arguments (Default: file=mock.json, port=8080)
cargo run -- --file test_data/mock.json --port 3000
```

### Build Single Binary
```bash
cargo build --release
# The single standalone binary will be generated at ./target/release/weekly-02-rust-mock-cli
```

## Configuration Example (mock.json)
```json
[
  {
    "path": "/api/v1/users",
    "method": "GET",
    "status": 200,
    "response_type": "static",
    "delay_ms": 1500,
    "queries": { "role": "admin" },
    "body": {
      "id": "{{uuid}}",
      "name": "Admin User",
      "role": "admin",
      "secret_code": "{{random_id}}"
    }
  },
  {
    "path": "/api/v1/echo",
    "method": "POST",
    "status": 200,
    "response_type": "echo",
    "delay_ms": 0,
    "queries": null,
    "body": null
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

## Notes
This is a small experimental project focused on learning and implementation rather than production readiness.

The project serves as a highly practical developer tool for rapid frontend prototyping and API integration testing.