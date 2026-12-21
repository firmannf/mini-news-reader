use axum::{Router, body::Bytes, extract::State, http::StatusCode, response::Html, routing::get};
use std::time::Duration;

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    feed_url: String,
}

#[tokio::main]
async fn main() {
    let feed_url = match std::env::var("FEED_URL") {
        Ok(url) if !url.is_empty() => url,
        _ => "https://news.ycombinator.com/rss".to_string(),
    };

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

// `&` goes first so the `&` in the other replacements is not escaped twice.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn is_safe_url(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    url.starts_with("http://") || url.starts_with("https://")
}

// The trimmed, escaped title, or the escaped fallback if it is missing or blank (FR-2.3, FR-2.5).
fn escaped_title_or(title: &Option<feed_rs::model::Text>, fallback: &str) -> String {
    let text = title.as_ref().map(|t| t.content.trim()).unwrap_or_default();
    escape(if text.is_empty() { fallback } else { text })
}

fn render(bytes: &[u8]) -> Result<String, feed_rs::parser::ParseFeedError> {
    let feed = feed_rs::parser::parse(bytes)?;
    let title = escaped_title_or(&feed.title, "Mini News Reader");

    let mut items = String::new();
    for entry in &feed.entries {
        let mut label = escaped_title_or(&entry.title, "(untitled)");
        // The first article link: not a comments link, rel missing or "alternate" (FR-2.6).
        let mut links = entry.links.iter();
        if let Some(link) =
            links.find(|l| l.target.is_none() && l.rel.as_deref().is_none_or(|r| r == "alternate"))
            && is_safe_url(&link.href)
        {
            label = format!("<a href=\"{}\">{label}</a>", escape(&link.href));
        }
        items.push_str(&format!("<li>{label}</li>\n"));
    }
    let body = if feed.entries.is_empty() {
        "<p>No headlines.</p>".to_string()
    } else {
        format!("<ul>\n{items}</ul>")
    };

    Ok(format!(
        "<!DOCTYPE html>\n<html>\n<head><meta charset=\"utf-8\"><title>{title}</title></head>\n\
         <body>\n<h1>{title}</h1>\n{body}\n</body>\n</html>\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;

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

    const RSS: &str = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Example News</title>
  <link>http://example.com/</link>
  <description>Example</description>
  <item><title>First story</title><link>http://example.com/1</link></item>
  <item><title>Second story</title><link>https://example.com/2</link></item>
</channel></rss>"#;

    #[test]
    fn rss_renders_title_and_entries_in_order() {
        let html = render(RSS.as_bytes()).unwrap();
        assert!(html.contains("<title>Example News</title>"));
        assert!(html.contains("<h1>Example News</h1>"));
        let first = html
            .find(r#"<a href="http://example.com/1">First story</a>"#)
            .expect("first entry is a link");
        let second = html
            .find(r#"<a href="https://example.com/2">Second story</a>"#)
            .expect("second entry is a link");
        assert!(first < second);
        // FR-2.4: one <li> per entry, inside a <ul>.
        assert!(html.contains("<ul>\n"));
        assert_eq!(html.matches("<li>").count(), 2);
    }

    const ATOM: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Atom News</title>
  <id>urn:uuid:feed</id>
  <updated>2026-12-21T00:00:00Z</updated>
  <entry>
    <title>Atom one</title>
    <id>urn:uuid:1</id>
    <updated>2026-12-21T00:00:00Z</updated>
    <link href="http://example.com/a1"/>
  </entry>
  <entry>
    <title>Atom two</title>
    <id>urn:uuid:2</id>
    <updated>2026-12-21T00:00:00Z</updated>
    <link href="https://example.com/a2"/>
  </entry>
</feed>"#;

    #[test]
    fn atom_renders_title_and_entries_as_links() {
        let html = render(ATOM.as_bytes()).unwrap();
        assert!(html.contains("<title>Atom News</title>"));
        assert!(html.contains("<h1>Atom News</h1>"));
        assert!(html.contains(r#"<a href="http://example.com/a1">Atom one</a>"#));
        assert!(html.contains(r#"<a href="https://example.com/a2">Atom two</a>"#));
    }

    const ODD_ENTRIES: &str = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Odd</title>
  <item><link>http://example.com/no-title</link></item>
  <item><title>   </title><link>http://example.com/blank-title</link></item>
  <item><title><![CDATA[  Padded title  ]]></title><link>http://example.com/padded</link></item>
  <item><title>No link here</title></item>
</channel></rss>"#;

    #[test]
    fn missing_or_blank_title_shows_untitled() {
        let html = render(ODD_ENTRIES.as_bytes()).unwrap();
        assert!(html.contains(r#"<a href="http://example.com/no-title">(untitled)</a>"#));
        assert!(html.contains(r#"<a href="http://example.com/blank-title">(untitled)</a>"#));
    }

    // FR-2.5 end to end. Note: feed-rs 3.1.0 already trims title text (also CDATA and
    // entity-encoded spaces), so this does not prove that `render`'s own `.trim()` works;
    // it would only fail if the page stopped showing trimmed titles.
    #[test]
    fn entry_titles_are_trimmed() {
        let html = render(ODD_ENTRIES.as_bytes()).unwrap();
        assert!(html.contains(r#"<a href="http://example.com/padded">Padded title</a>"#));
    }

    // FR-2.6: of several article links (no rel, or rel="alternate"), the first one wins.
    #[test]
    fn entry_links_to_its_first_article_link() {
        let two_links = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Two links</title>
  <id>urn:uuid:feed</id>
  <updated>2026-12-21T00:00:00Z</updated>
  <entry>
    <title>Many links</title>
    <id>urn:uuid:1</id>
    <updated>2026-12-21T00:00:00Z</updated>
    <link href="http://example.com/first"/>
    <link rel="alternate" href="http://example.com/second"/>
  </entry>
</feed>"#;
        let html = render(two_links.as_bytes()).unwrap();
        assert!(html.contains(r#"<a href="http://example.com/first">Many links</a>"#));
        assert!(!html.contains("example.com/second"));
    }

    // T-5 (FR-2.6): an RSS <comments> link listed before <link> is skipped, and an item whose
    // only link is <comments> is plain text. feed-rs puts both into `entry.links`, in order.
    #[test]
    fn rss_comments_link_is_not_the_article_link() {
        let feed = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Comments</title>
  <item><title>Story</title><comments>http://example.com/c1</comments>
        <link>http://example.com/story</link></item>
  <item><title>Only comments</title><comments>http://example.com/c2</comments></item>
</channel></rss>"#;
        let html = render(feed.as_bytes()).unwrap();
        assert!(html.contains(r#"<a href="http://example.com/story">Story</a>"#));
        assert!(html.contains("<li>Only comments</li>"));
        assert!(!html.contains("example.com/c"), "comments link in output");
    }

    // T-5 (FR-2.6): an Atom link whose rel is not "alternate" (an enclosure, replies) is
    // skipped, even when it comes first.
    #[test]
    fn atom_non_alternate_link_is_not_the_article_link() {
        let feed = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Podcast</title>
  <id>urn:uuid:feed</id>
  <updated>2026-12-21T00:00:00Z</updated>
  <entry>
    <title>Episode</title>
    <id>urn:uuid:1</id>
    <updated>2026-12-21T00:00:00Z</updated>
    <link rel="enclosure" type="audio/mpeg" href="http://example.com/ep.mp3"/>
    <link rel="alternate" href="http://example.com/ep"/>
  </entry>
  <entry>
    <title>Only replies</title>
    <id>urn:uuid:2</id>
    <updated>2026-12-21T00:00:00Z</updated>
    <link rel="replies" href="http://example.com/replies"/>
  </entry>
</feed>"#;
        let html = render(feed.as_bytes()).unwrap();
        assert!(html.contains(r#"<a href="http://example.com/ep">Episode</a>"#));
        assert!(html.contains("<li>Only replies</li>"));
        assert!(!html.contains("ep.mp3") && !html.contains("/replies"));
    }

    #[test]
    fn entry_without_link_is_plain_text() {
        let html = render(ODD_ENTRIES.as_bytes()).unwrap();
        assert!(html.contains("<li>No link here</li>"));
        assert!(!html.contains(">No link here</a>"));
    }

    #[test]
    fn feed_with_no_entries_says_no_headlines() {
        let empty = r#"<?xml version="1.0"?>
<rss version="2.0"><channel><title>Empty</title></channel></rss>"#;
        let html = render(empty.as_bytes()).unwrap();
        assert!(html.contains("No headlines."));
        assert!(!html.contains("<ul>"));
        assert!(html.contains("<h1>Empty</h1>"));
        // FR-2.3, FR-2.7: still a complete document.
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.trim_end().ends_with("</html>"));
    }

    #[test]
    fn bytes_that_are_not_a_feed_are_an_error() {
        assert!(render(b"not a feed").is_err());
    }

    #[test]
    fn feed_without_title_uses_default_title() {
        let untitled = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <item><title>Story</title><link>http://example.com/s</link></item>
</channel></rss>"#;
        let html = render(untitled.as_bytes()).unwrap();
        assert!(html.contains("<title>Mini News Reader</title>"));
        assert!(html.contains("<h1>Mini News Reader</h1>"));
    }

    #[test]
    fn blank_feed_title_uses_default_title() {
        let blank = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>   </title>
  <item><title>Story</title><link>http://example.com/s</link></item>
</channel></rss>"#;
        let html = render(blank.as_bytes()).unwrap();
        assert!(html.contains("<title>Mini News Reader</title>"));
        assert!(html.contains("<h1>Mini News Reader</h1>"));
    }

    // T-3 (FR-4.1): the feed title and an entry title are escaped, not written raw.
    #[test]
    fn feed_and_entry_titles_are_escaped() {
        let evil = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>&lt;script&gt;alert(1)&lt;/script&gt; &amp; "feed" 'x'</title>
  <item><title>&lt;script&gt;alert(2)&lt;/script&gt; &amp; "item" 'y'</title>
        <link>http://example.com/1</link></item>
</channel></rss>"#;
        let html = render(evil.as_bytes()).unwrap();
        assert!(!html.contains("<script>"), "raw <script> in output");
        let feed = "&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;feed&quot; &#39;x&#39;";
        let item = "&lt;script&gt;alert(2)&lt;/script&gt; &amp; &quot;item&quot; &#39;y&#39;";
        assert!(html.contains(&format!("<title>{feed}</title>")));
        assert!(html.contains(&format!("<h1>{feed}</h1>")));
        assert!(html.contains(&format!(r#"<a href="http://example.com/1">{item}</a>"#)));
    }

    // T-3 (FR-4.1): a link URL is escaped too, so it cannot break out of the href attribute.
    // feed-rs rewrites a URL it can parse (it percent-encodes `<` and `'` in a query), but keeps one it
    // cannot parse as written. The `<script>` in the host makes this URL unparseable, so
    // `render` really receives the raw `&`, `"`, `'` and `<`.
    #[test]
    fn link_url_is_escaped() {
        let feed = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Links</title>
  <item><title>Story</title><link>http://ex&lt;script&gt;ample.com/?a=1&amp;b="2"&amp;c='3'</link></item>
</channel></rss>"#;
        let html = render(feed.as_bytes()).unwrap();
        assert!(!html.contains("<script>"), "raw <script> in output");
        let href = "http://ex&lt;script&gt;ample.com/?a=1&amp;b=&quot;2&quot;&amp;c=&#39;3&#39;";
        assert!(html.contains(&format!(r#"<a href="{href}">Story</a>"#)));
    }

    // T-4 (FR-2.6, FR-4.2): an unsafe URL is never put in an href; the title stays as text.
    #[test]
    fn javascript_link_is_plain_text() {
        let feed = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Unsafe</title>
  <item><title>Click me</title><link>javascript:alert(1)</link></item>
</channel></rss>"#;
        let html = render(feed.as_bytes()).unwrap();
        assert!(!html.contains("javascript:"), "javascript: URL in output");
        assert!(!html.contains("<a "), "unsafe entry became a link");
        assert!(html.contains("<li>Click me</li>"));
    }

    // T-4 (FR-4.2): the scheme check ignores case. feed-rs lower-cases the scheme of a URL it
    // can parse, so the second entry (invalid port, kept as written) is the one that really
    // reaches `is_safe_url` as `HTTPS://`.
    #[test]
    fn uppercase_https_link_is_a_link() {
        let feed = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Shouting</title>
  <item><title>Loud</title><link>HTTPS://example.com/a</link></item>
  <item><title>Louder</title><link>HTTPS://example.com:x/b</link></item>
</channel></rss>"#;
        let html = render(feed.as_bytes()).unwrap();
        assert!(html.contains(r#"<a href="https://example.com/a">Loud</a>"#));
        assert!(html.contains(r#"<a href="HTTPS://example.com:x/b">Louder</a>"#));
    }
}
