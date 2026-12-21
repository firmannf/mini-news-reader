# Requirements: Mini News Reader — V1

Status: approved (2026-12-21)
Source: [intent.md](intent.md). This document is the source of truth; requirement IDs
(FR-x, NFR-x, T-x) are cited in commits and PRs.

## 1. Objective

A Rust + Axum web app that shows the current headlines of one RSS/Atom feed as a plain
HTML page at `http://127.0.0.1:3000`. Every headline links to the original article.

- **User:** the developer, opening the page once a day in a browser on their own machine.
- **Why:** to learn Axum routing and handlers, calling an HTTP service with `reqwest`, and
  parsing real-world data with `feed-rs`, by building something small enough to finish
  in one sitting.
- **Success:** `cargo run`, open the page, see today's headlines, click through to an
  article; a broken feed gives a short error page, never a crash.

### 1.1 Decisions made during the interview (2026-12-21)

| Topic | Decision |
|---|---|
| Feed URL | `FEED_URL` env var, default `https://news.ycombinator.com/rss` |
| Headline count | Every entry in the feed, in feed order |
| Page content | Feed title as `<title>`/`<h1>`, then a list of linked headlines |
| Error page | HTTP 502, short generic message; details only in the terminal log |
| Timeout + User-Agent | In V1 (promoted from intent.md's "optional next step 3") |
| Incomplete entries | Keep them: fallback title, title shown as plain text if the link is missing or unsafe |
| Link target | Same tab (plain `<a href>`) |
| Size budget | Aim for about 40 non-test lines; up to 200 is fine when correctness needs it (raised from 90 to 100 on 2026-12-21 for the readable integrated version, then to 200 the same day for the JSON endpoint, FR-6) |
| JSON endpoint | `GET /api/headlines`, added 2026-12-21; JSON written by hand, no `serde` (FR-6) |

## 2. Functional requirements

### FR-1 Server

- **FR-1.1** `cargo run` starts a server bound to `127.0.0.1:3000` and prints the address it
  listens on.
- **FR-1.2** The routes are `GET /` (FR-2) and `GET /api/headlines` (FR-6). Any other path
  gets Axum's default `404`.
- **FR-1.3** The feed URL is read once at startup from the `FEED_URL` environment variable.
  If it is unset or empty, the default `https://news.ycombinator.com/rss` is used.

### FR-2 Headlines page (`GET /`)

- **FR-2.1** Each request downloads the feed fresh. There is no cache (deferred, §8).
- **FR-2.2** The body is parsed with `feed-rs`; both RSS 2.0 and Atom are supported.
- **FR-2.3** On success the response is `200` with a complete HTML document
  (`Content-Type: text/html; charset=utf-8`). `<title>` and `<h1>` contain the feed's title,
  or `Mini News Reader` if the feed has none.
- **FR-2.4** The page contains a `<ul>` with one `<li>` per feed entry: every entry, in the
  order the feed lists them.
- **FR-2.5** An entry's text is its title, with surrounding whitespace trimmed. An entry with
  no title, or an empty one, shows `(untitled)`.
- **FR-2.6** An entry's link is the `href` of its first article link: a link that is not a
  comments link and whose `rel` is missing or `alternate`. If that URL is safe (FR-4.2), the
  title is wrapped in `<a href="…">` and opens in the same tab. If there is no such link, or it
  is not safe, the title is shown as plain text. No entry is dropped.
- **FR-2.7** A feed with zero entries still returns `200`, and the page says `No headlines.`
  in place of the list.

### FR-3 Errors

- **FR-3.1** These all produce an HTTP `502 Bad Gateway` with a short HTML page saying
  `Could not load the feed.`:
  connection, DNS or timeout errors; non-2xx responses (via `error_for_status()`);
  errors while reading the body; parse errors.
- **FR-3.2** The error page has no error details. The details are logged to stderr with
  `eprintln!`.
- **FR-3.3** Request handling never panics. Network and parse results are handled with `?`
  or `match`, never `unwrap()`/`expect()`. (These are allowed in `main` during startup,
  for example when binding the port or building the client.)

### FR-4 Output safety

- **FR-4.1** Every feed-derived string (feed title, entry titles, link URLs) goes through a
  hand-written `escape` helper before it is written into HTML. It escapes `&`, `<`, `>`, `"`
  and `'`.
- **FR-4.2** A URL is safe to put in an `href` only if, after trimming surrounding
  whitespace, it starts with `http://` or `https://`, compared case-insensitively (so
  `HTTPS://…` is accepted). Anything else (`javascript:`, `data:`, relative paths, an empty
  string) falls back to plain text (FR-2.6).

### FR-5 HTTP client

- **FR-5.1** One `reqwest::Client` is built in `main` with a 5-second timeout and the header
  `User-Agent: mini-news-reader/0.1`.
- **FR-5.2** The client and the feed URL go to the handlers through Axum `State`. No client is
  built per request.

### FR-6 JSON headlines (`GET /api/headlines`)

- **FR-6.1** Each request downloads and parses the feed exactly as `GET /` does (FR-2.1, FR-2.2).
- **FR-6.2** On success the response is `200` with `Content-Type: application/json` and a body
  of the form `{"title":"…","headlines":[{"title":"…","url":"…"},…]}`. The titles and the
  order of entries follow the same rules as the HTML page (FR-2.3–FR-2.5). A feed with zero
  entries gives `"headlines":[]`.
- **FR-6.3** `url` is the entry's article link chosen as in FR-2.6. It is a string only if it
  is safe (FR-4.2); otherwise it is `null`. No entry is dropped.
- **FR-6.4** The JSON is written by hand (no `serde`, NFR-1). Every string goes through a
  hand-written `json_escape` helper that puts a `\` before `"` and `\`, and writes control
  characters below U+0020 as `\u00XX` (a newline becomes `\u000a`). Strings are not
  HTML-escaped.
- **FR-6.5** The errors of FR-3.1 produce a `502` with `Content-Type: application/json` and the
  body `{"error":"Could not load the feed."}`. FR-3.2 and FR-3.3 apply: details only in the
  log, no panics.

## 3. Non-functional requirements

- **NFR-1 Dependencies.** Rust edition 2024. The only crates are `axum` 0.8, `tokio`
  (features `macros`, `rt-multi-thread`), `reqwest` and `feed-rs`, with no
  dev-dependencies. Small helpers such as `escape` are written by hand.
- **NFR-2 Single file.** All code is in `src/main.rs`, with tests in a
  `#[cfg(test)] mod tests` at the bottom.
- **NFR-3 Size.** Aim for about 40 lines of non-test code. 60–200 lines is fine when
  correctness needs it. Tests don't count toward this.
- **NFR-4 Bounded latency.** A slow or unresponsive feed can't hang a request much longer
  than the 5 s client timeout (FR-5.1).
- **NFR-5 Polite client.** Outgoing requests identify the app with its User-Agent (FR-5.1).
- **NFR-6 Quality gates.** `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt --check`
  all pass.
- **NFR-7 Testable shape.** Fetching stays in request handling: both handlers call one shared
  async `load` helper that fetches, renders and logs failures. Rendering is a pure function over
  the response bytes:
  `fn render(bytes: &[u8]) -> Result<String, feed_rs::parser::ParseFeedError>`, and
  `fn render_json(bytes: &[u8])` with the same return type. Both use a shared pure `parse`
  step that picks titles and safe links once.
- **NFR-8 Readability.** This is a learning project: plain, readable code over clever code.
  No macros or abstractions beyond what the features need.

## 4. Verification

### 4.1 Automated tests (`cargo test`, offline)

The tests use inline RSS/Atom fixture strings and never touch a live feed.

| ID | Covers | Test |
|---|---|---|
| T-1 | FR-2.2–2.4, FR-2.6 | `render` on an RSS fixture with 2 entries returns HTML with the feed title in `<h1>` and both entries as `<a href="…">title</a>`, in fixture order. |
| T-2 | FR-2.2 | `render` on an Atom fixture returns the feed title and its entries as links. |
| T-3 | FR-4.1 | A feed title, an entry title and a link that contain `<script>`, `&`, `"` and `'` come out escaped. The output has no raw `<script>`. |
| T-4 | FR-2.6, FR-4.2 | An entry linking to `javascript:alert(1)` is shown as plain text. The output has no `href` with `javascript:`. An entry linking to `HTTPS://example.com/a` is rendered as a link. |
| T-5 | FR-2.5, FR-2.6 | An entry with no title shows `(untitled)`. An entry with no link shows its title as plain text. An RSS `<comments>` link or an Atom link with another `rel` (e.g. `enclosure`) is skipped, even when listed first; an entry with only such links shows its title as plain text. |
| T-6 | FR-2.7, FR-3.1 | A feed with zero entries renders `No headlines.`. Bytes that are not a feed make `render` return `Err`. |
| T-7 | FR-3.1, FR-3.2, FR-3.3 | Calling the handler with state that points at `http://127.0.0.1:9/` (a closed port) returns `502` and an HTML body with `Could not load the feed.` (`#[tokio::test]`, body read with `axum::body::to_bytes`). |
| T-8 | FR-6.2 | `render_json` on the RSS fixture returns the feed title and both headlines with their URLs, in fixture order. A feed with zero entries gives `"headlines":[]`. |
| T-9 | FR-6.3, FR-6.4 | An entry with an unsafe or missing link has `"url":null`. A title with `"`, `\`, a newline and `<script>` is JSON-escaped and not HTML-escaped. `json_escape` has unit tests. |
| T-10 | FR-6.5 | Calling the JSON handler with state that points at `http://127.0.0.1:9/` returns `502`, `Content-Type: application/json` and `{"error":"Could not load the feed."}`, with no error details. |

### 4.2 Manual acceptance (from intent.md "Done when")

1. `cargo run` prints the address and serves `http://127.0.0.1:3000`.
2. Opening it shows the current Hacker News headlines.
3. Clicking a headline opens the original article in the same tab.
4. `FEED_URL=http://127.0.0.1:9/ cargo run`, then opening the page, shows the 502 error page,
   and the server keeps running and logs the error.
5. `curl -i http://127.0.0.1:3000/api/headlines` returns `200`, `Content-Type: application/json`
   and the same headlines as the page.

## 5. Commands

```
Run:          cargo run
Run (custom): FEED_URL=https://example.com/feed.xml cargo run
Test:         cargo test
Lint:         cargo clippy -- -D warnings
Format check: cargo fmt --check
```

## 6. Project structure

```
mini-news-reader/
├── Cargo.toml           → the four dependencies (NFR-1)
├── AGENTS.md / CLAUDE.md → agent instructions
├── docs/
│   ├── intent.md        → why the project exists
│   └── requirements.md  → this document
└── src/
    └── main.rs          → all code + #[cfg(test)] mod tests (NFR-2)
```

## 7. Code style

Plain functions, explicit `match` on fallible calls in request handling, a pure `render`.
For example:

```rust
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

async fn load(app: &AppState, render: Render) -> Option<String> {
    let bytes = match fetch(app).await {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("fetch {}: {e}", app.feed_url);
            return None;
        }
    };
    match render(&bytes) {
        Ok(text) => Some(text),
        Err(e) => {
            eprintln!("parse {}: {e}", app.feed_url);
            None
        }
    }
}

async fn index(State(app): State<AppState>) -> (StatusCode, Html<String>) {
    match load(&app, render).await {
        Some(html) => (StatusCode::OK, Html(html)),
        None => (StatusCode::BAD_GATEWAY, Html(ERROR_PAGE.to_string())),
    }
}
```

- Code is formatted by `rustfmt` and has no clippy warnings.
- Names are `snake_case` and describe what the thing does (`render`, `escape`, `is_safe_url`).
- Log lines say what failed and for which URL.

## 8. Boundaries

- **Always:** run test, clippy and fmt before reporting a change as done; escape
  feed-derived text; cite requirement IDs in commits and PRs; add or update a T-x test for
  any behaviour that changes.
- **Ask first:** starting a deferred step (below); adding any crate; editing this document;
  changing the bind address `127.0.0.1:3000` or the default feed URL.
- **Never:** database, background jobs or timers, accounts or login, JS frameworks, web
  scraping; `unwrap()`/`expect()` in request handling; live feeds in tests; committing
  `target/`, `.env` or `CLAUDE.local.md`.

## 9. Success criteria (V1 is done when)

- [x] FR-1 … FR-6 are implemented in `src/main.rs`.
- [x] T-1 … T-10 pass with `cargo test`, offline.
- [x] `cargo clippy -- -D warnings` and `cargo fmt --check` pass.
- [x] Non-test code is 200 lines or fewer (NFR-3).
- [x] The manual acceptance steps in §4.2 pass.

## 10. Out of scope (deferred to later versions)

Each item is independent and needs approval before it starts.

- **Several feeds**: a fixed list of 3–4 feeds, `GET /feed/{name}` and links on the home page.
  Deferred to keep V1 to one route.
- **In-memory cache**: `Arc<Mutex<…>>` holding the last result for 10 minutes. Deferred
  because V1 fetches fresh on every request.
- **Nicer page**: inline CSS or an `askama` template. Deferred because it adds a crate or
  lines without teaching the core goals.
- **More entry metadata** (published date, source domain): deferred to keep `render` small.
- **Response size limit** on the feed body: deferred. The timeout already bounds slow feeds,
  and the default feed is trusted.

## 11. Differences from intent.md and AGENTS.md

- intent.md says `http://localhost:3000`; the server binds `127.0.0.1:3000` (IPv4 loopback).
  `http://localhost:3000` usually works in browsers too.
- intent.md lists the 5 s timeout as optional step 3; V1 includes it (FR-5.1), as decided in
  the interview. The remaining optional steps are in §10.
- intent.md's layout puts `intent.md` at the repo root; it is actually in `docs/`.
- AGENTS.md says a URL goes in `href` "only if it starts with `http://` or `https://`". That
  check is case-insensitive here (FR-4.2).
- intent.md describes "a single route, `GET /`". Since FR-6 (2026-12-21) there is a second
  route, `GET /api/headlines`, which serves the same headlines as JSON (FR-1.2).

## 12. Open questions

None. (Resolved 2026-12-21: the URL scheme check in FR-4.2 is case-insensitive.)
