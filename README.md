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
