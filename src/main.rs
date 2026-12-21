#![allow(dead_code, unused_imports, unused_variables)] // CONTRACT: removed in Task 5

use axum::{Router, body::Bytes, extract::State, http::StatusCode, response::Html, routing::get};
use std::time::Duration;

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    feed_url: String,
}

// ==== lane A: server ====

#[tokio::main]
async fn main() {} // STUB(lane A)

async fn fetch(app: &AppState) -> Result<Bytes, reqwest::Error> {
    todo!("STUB(lane A)")
}

async fn index(State(app): State<AppState>) -> (StatusCode, Html<String>) {
    todo!("STUB(lane A)")
}

fn error_page() -> (StatusCode, Html<String>) {
    todo!("STUB(lane A)")
}

// ==== end lane A ====

// ==== lane B: safety helpers ====

fn escape(s: &str) -> String {
    s.to_string() // STUB(lane B): identity
}

fn is_safe_url(url: &str) -> bool {
    true // STUB(lane B): accept all
}

// ==== end lane B ====

// ==== lane C: render ====

fn render(bytes: &[u8]) -> Result<String, feed_rs::parser::ParseFeedError> {
    todo!("STUB(lane C)")
}

// ==== end lane C ====

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;

    // ==== lane A tests ====

    // ==== end lane A tests ====

    // ==== lane B tests ====

    // ==== end lane B tests ====

    // ==== lane C tests ====

    // ==== end lane C tests ====
}
