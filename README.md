# weekly-02-rust-mock-cli

A lightweight, blazing-fast API Mock Server CLI built with Rust.

This project was created as part of my weekly development series.

## Features
 - Instant Mocking
 - Dynamic Query Routing
 - Request Echoing
 - Response Delay Simulation
 - CORS Enabled
 - Dynamic Data Generation
 - Real-time Logging
 - Zero Dependencies (Runtime)

## Tech Stack
 - Rust
 - tokio
 - axum
 - serde
 - clap
 - uuid / rand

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
