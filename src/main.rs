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
async fn main() {
    // An unset or empty FEED_URL means the default feed (FR-1.3).
    let feed_url = match std::env::var("FEED_URL") {
        Ok(url) if !url.is_empty() => url,
        _ => "https://news.ycombinator.com/rss".to_string(),
    };

    // One client for the whole app, shared through State (FR-5.1, FR-5.2).
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("mini-news-reader/0.1")
        .build()
        .unwrap();
    let app = Router::new()
        .route("/", get(index))
        .with_state(AppState { client, feed_url });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn fetch(app: &AppState) -> Result<Bytes, reqwest::Error> {
    app.client
        .get(&app.feed_url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await
}

async fn index(State(app): State<AppState>) -> (StatusCode, Html<String>) {
    let bytes = match fetch(&app).await {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("fetch {}: {e}", app.feed_url);
            return error_page();
        }
    };
    match render(&bytes) {
        Ok(html) => (StatusCode::OK, Html(html)),
        Err(e) => {
            eprintln!("parse {}: {e}", app.feed_url);
            error_page()
        }
    }
}

fn error_page() -> (StatusCode, Html<String>) {
    let html = "<!DOCTYPE html><html><head><title>Error</title></head>\
                <body><p>Could not load the feed.</p></body></html>";
    (StatusCode::BAD_GATEWAY, Html(html.to_string()))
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

    // T-7: a feed that cannot be fetched gives a 502 page without error details.
    #[tokio::test]
    async fn index_returns_502_when_fetch_fails() {
        let app = AppState {
            // Same 5 s timeout as `main`, so the test cannot hang if something listens on port 9.
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap(),
            feed_url: "http://127.0.0.1:9/".to_string(), // closed port
        };

        let response = index(State(app)).await.into_response();

        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("Could not load the feed."));
        // FR-3.2: no details (neither the feed URL nor the connection error) in the page.
        assert!(!body.contains("127.0.0.1"));
        assert!(!body.to_lowercase().contains("refused"));
    }

    // ==== end lane A tests ====

    // ==== lane B tests ====

    // ==== end lane B tests ====

    // ==== lane C tests ====

    // ==== end lane C tests ====
}
