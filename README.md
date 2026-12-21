# Mini News Reader

A small Rust + Axum web app that shows the headlines of one RSS/Atom feed as a plain HTML
page at <http://127.0.0.1:3000>. Each headline links to the original article.

It is a learning project for Axum routing and handlers, calling an HTTP service with
`reqwest`, and parsing feeds with `feed-rs`. See [docs/intent.md](docs/intent.md) for why
it exists and [docs/requirements.md](docs/requirements.md) for the full spec.

## Quick start

Requires a Rust toolchain that supports edition 2024 (Rust 1.85 or later).

```sh
cargo run
```

Then open <http://127.0.0.1:3000>. By default the app reads the Hacker News feed
(`https://news.ycombinator.com/rss`).

To use a different feed, set `FEED_URL`:

```sh
FEED_URL=https://example.com/feed.xml cargo run
```

## How it works

- There are two routes: `GET /` (the HTML page) and `GET /api/headlines` (the same
  headlines as JSON). Each request downloads the feed fresh (there is no cache).
- The feed is parsed with `feed-rs`, so both RSS 2.0 and Atom work.
- The page lists every entry in feed order. An entry without a title shows `(untitled)`.
  A title is a link only if its URL starts with `http://` or `https://`; otherwise it is
  plain text.
- All feed text is HTML-escaped before it goes into the page.
- Requests use a 5-second timeout and the `User-Agent: mini-news-reader/0.1` header.
- If the feed can't be fetched or parsed, the page returns `502` with
  `Could not load the feed.`, and the details are logged to the terminal.

## Code flow (`src/main.rs`)

### Startup

`main` runs once, when you start the app:

1. Read `FEED_URL`, or use the Hacker News feed if it is unset or empty.
2. Build one `reqwest::Client` (5 s timeout, `User-Agent: mini-news-reader/0.1`).
3. Build the `Router` with the two routes and put the client and feed URL in `AppState`.
4. Bind `127.0.0.1:3000` and serve requests.

### One request

Both routes follow the same path. They differ only in the render function they pass to
`load` (`render` for HTML, `render_json` for JSON) and in the error body they send.

```mermaid
sequenceDiagram
    autonumber
    participant B as Browser / curl
    participant H as index / headlines_json
    participant L as load
    participant F as fetch
    participant S as Feed server
    participant R as render / render_json
    participant P as parse

    B->>H: GET / or GET /api/headlines
    H->>L: load(&app, render fn)
    L->>F: fetch(&app)
    F->>S: GET feed_url (reqwest)
    S-->>F: response
    Note over F: error_for_status(): non-2xx is an error
    alt network error or non-2xx
        F-->>L: Err
        L->>L: eprintln!("fetch ...")
        L-->>H: None
        H-->>B: 502 + error page / {"error": ...}
    else bytes received
        F-->>L: Ok(bytes)
        L->>R: render(&bytes)
        R->>P: parse(bytes)
        Note over P: feed_rs::parser::parse<br/>title_or() fallbacks<br/>first article link<br/>is_safe_url() filter
        alt not a valid feed
            P-->>R: Err
            R-->>L: Err
            L->>L: eprintln!("parse ...")
            L-->>H: None
            H-->>B: 502 + error page / {"error": ...}
        else parsed
            P-->>R: Ok(Page)
            Note over R: escape() for HTML<br/>json_escape() for JSON
            R-->>L: Ok(String)
            L-->>H: Some(String)
            H-->>B: 200 + HTML page / JSON
        end
    end
```

### What each function does

| Function           | Role                                                                    |
|--------------------|-------------------------------------------------------------------------|
| `main`             | Builds the client, router and state, then serves on `127.0.0.1:3000`.   |
| `index`            | Handler for `GET /`: calls `load` with `render`, 502 HTML on failure.   |
| `headlines_json`   | Handler for `GET /api/headlines`: calls `load` with `render_json`.      |
| `load`             | Runs `fetch` then the render function, logs any error, returns `Option`. |
| `fetch`            | Downloads the feed bytes; non-2xx responses become errors.              |
| `parse`            | Turns bytes into a `Page`: titles with fallbacks and safe URLs only.    |
| `render`           | Pure: bytes → HTML string, every feed string passed through `escape`.   |
| `render_json`      | Pure: bytes → JSON string, every feed string through `json_escape`.     |
| `title_or`         | Trimmed title, or a fallback (`(untitled)`, `Mini News Reader`).        |
| `is_safe_url`      | `true` only for `http://` / `https://` URLs.                            |
| `escape`           | HTML-escapes `& < > " '`.                                               |
| `json_escape`      | Escapes `"`, `\` and control characters for JSON strings.               |

Fetching happens only in the handlers (through `load`); `parse`, `render` and
`render_json` are pure functions over bytes, which is why the tests can call them with
inline fixtures and no network.

## JSON API

```sh
curl http://127.0.0.1:3000/api/headlines
```

```json
{"title":"Hacker News","headlines":[{"title":"Some story","url":"https://example.com/"}]}
```

`url` is `null` when an entry has no safe `http://`/`https://` link. If the feed can't be
fetched or parsed, the response is `502` with `{"error":"Could not load the feed."}`.

## Development

| Task         | Command                        |
|--------------|--------------------------------|
| Run          | `cargo run`                    |
| Test         | `cargo test` (offline)         |
| Lint         | `cargo clippy -- -D warnings`  |
| Format check | `cargo fmt --check`            |

All code lives in [src/main.rs](src/main.rs), with tests at the bottom. The tests use
inline RSS/Atom fixtures and never contact a live feed.

## Project layout

```
mini-news-reader/
├── Cargo.toml
├── AGENTS.md / CLAUDE.md   agent instructions
├── docs/
│   ├── intent.md           why the project exists
│   └── requirements.md     the spec (FR-x, NFR-x, T-x IDs)
├── tasks/                  plan and progress notes
└── src/
    └── main.rs             all code and tests
```
