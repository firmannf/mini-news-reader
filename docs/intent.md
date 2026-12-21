# Intent: Mini News Reader

## Purpose

A small web app, built with Rust and Axum, that shows the latest headlines from an RSS feed as a simple web page. Its purpose is learning: practice the basics of Axum and async Rust on something useful enough to open every day.

## Goals

- Learn Axum routing, handlers and HTML responses
- Learn to call an external HTTP service from a handler with `reqwest`
- Learn to parse real-world data (RSS/Atom) with `feed-rs`
- Finish a working version in one sitting (about 40 lines in one file)

## Non-goals

- No database
- No background jobs or scheduled fetching
- No user accounts, login or bookmarks
- No JavaScript frontend framework
- No web scraping: RSS/Atom feeds only

## Core feature (version 1)

A single route, `GET /`, that:

1. Downloads one RSS feed (for example, Hacker News: `https://news.ycombinator.com/rss`)
2. Parses it into a list of entries
3. Returns an HTML page listing each title as a link to the article

If the feed can't be fetched or parsed, the page shows a short error message instead of crashing.

## Stack

| Crate     | Role                              |
|-----------|-----------------------------------|
| `axum`    | Web server and routing            |
| `tokio`   | Async runtime                     |
| `reqwest` | Download the feed                 |
| `feed-rs` | Parse RSS/Atom into Rust structs  |

## Project layout

```
mini-news-reader/
├── Cargo.toml
├── intent.md
└── src/
    └── main.rs
```

## Optional next steps

Each step is independent and small. Stop whenever it feels done.

1. **Several feeds:** keep a fixed list of 3–4 feeds and add `GET /feed/{name}` to pick one, with links to each feed on the home page.
2. **In-memory cache:** store the last fetched result with a timestamp in shared state (`Arc<Mutex<...>>`) and reuse it for 10 minutes.
3. **Timeout:** give the HTTP client a timeout (for example, 5 seconds) so a slow feed can't hang the page.
4. **Nicer page:** add a little inline CSS, or move the HTML into an `askama` template.

## Done when

- `cargo run` starts the server on `http://localhost:3000`
- Opening that address shows a list of current headlines
- Clicking a headline opens the original article
- A broken feed URL shows an error message, not a crash
