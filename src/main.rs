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

// `&` goes first so the `&` in the other replacements is not escaped twice.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// `str::get` returns None (instead of panicking) when the cut is not on a char boundary.
fn is_safe_url(url: &str) -> bool {
    let url = url.trim();
    let starts_with = |prefix: &str| {
        url.get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    };
    starts_with("http://") || starts_with("https://")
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

    #[test]
    fn escape_replaces_all_five_special_characters() {
        assert_eq!(
            escape("<a href=\"x\">&'"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
    }

    #[test]
    fn escape_does_not_double_escape_ampersand() {
        assert_eq!(escape("a & b"), "a &amp; b");
        assert_eq!(escape("&lt;"), "&amp;lt;");
    }

    #[test]
    fn escape_leaves_plain_text_unchanged() {
        assert_eq!(escape("Hello, world 123"), "Hello, world 123");
    }

    #[test]
    fn escape_keeps_non_ascii_text() {
        assert_eq!(escape("héllo <b>"), "héllo &lt;b&gt;");
    }

    #[test]
    fn is_safe_url_accepts_http_and_https() {
        assert!(is_safe_url("http://a"));
        assert!(is_safe_url("https://a"));
    }

    #[test]
    fn is_safe_url_scheme_is_case_insensitive() {
        assert!(is_safe_url("HTTPS://example.com/a"));
    }

    #[test]
    fn is_safe_url_trims_surrounding_whitespace() {
        assert!(is_safe_url("  https://a  "));
    }

    #[test]
    fn is_safe_url_rejects_other_schemes() {
        assert!(!is_safe_url("javascript:alert(1)"));
        assert!(!is_safe_url("data:text/html,x"));
        assert!(!is_safe_url("ftp://a"));
    }

    #[test]
    fn is_safe_url_rejects_relative_and_empty() {
        assert!(!is_safe_url("/relative"));
        assert!(!is_safe_url(""));
    }

    #[test]
    fn is_safe_url_rejects_partial_schemes_without_panicking() {
        assert!(!is_safe_url("http"));
        assert!(!is_safe_url("http:/"));
        assert!(!is_safe_url("é"));
        // The 7th (http://) and 8th (https://) byte falls in the middle of "é".
        assert!(!is_safe_url("abcdefé"));
        assert!(!is_safe_url("abcdefgé"));
    }

    #[test]
    fn is_safe_url_accepts_uppercase_http_and_tab_or_newline_padding() {
        assert!(is_safe_url("HTTP://example.com"));
        assert!(is_safe_url("\thttp://a\n"));
    }

    #[test]
    fn is_safe_url_rejects_protocol_relative_and_broken_schemes() {
        assert!(!is_safe_url("//evil.com"));
        assert!(!is_safe_url("https:/\\evil"));
        assert!(!is_safe_url("java\nscript:alert(1)"));
    }

    #[test]
    fn is_safe_url_leading_whitespace_does_not_smuggle_bad_scheme() {
        assert!(!is_safe_url("  javascript:alert(1)"));
    }

    // ==== end lane B tests ====

    // ==== lane C tests ====

    // ==== end lane C tests ====
}
