# Mini News Reader

A Rust + Axum web app that serves the headlines of one RSS/Atom feed at
`http://127.0.0.1:3000`, as an HTML page (`GET /`) and as JSON (`GET /api/headlines`).
It is a learning project: prefer plain, readable code to clever code.

- [docs/requirements.md](docs/requirements.md) is the source of truth (IDs like FR-2.4, T-3).
  Read the section that covers your task and cite its IDs in commit messages and PRs.
  If this file and the requirements disagree, follow the requirements and point out the mismatch.
- [docs/intent.md](docs/intent.md) explains why the project exists.

## Commands

- Run: `cargo run`
- Test: `cargo test` (offline)
- Lint: `cargo clippy -- -D warnings`
- Format check: `cargo fmt --check`

Before reporting a change as done, run test, clippy and the format check, and say whether they passed.

## Stack and layout
- Rust edition 2024. Dependencies are `axum` 0.8, `tokio` (`macros`, `rt-multi-thread`),
  `reqwest` and `feed-rs` (NFR-1). Write small helpers by hand instead of adding a crate,
  including dev-dependencies.
- Put all code in `src/main.rs`, with tests in a `#[cfg(test)] mod tests` at the bottom (NFR-2).

## Code conventions
- Keep fetching in request handling (the handlers call a shared `load` helper) and make
  rendering a pure function over bytes, e.g. `fn render(bytes: &[u8]) -> Result<String, Error>`
  and `render_json` (NFR-7).
- Build one `reqwest::Client` in `main` (5 s timeout, `User-Agent: mini-news-reader/0.1`) and
  pass it with the feed URL through Axum `State` (FR-5, NFR-4, NFR-5).
- In request handling, use `?` or `match` on network and parse results, not `unwrap()`/`expect()`.
  Fetch errors, non-2xx responses (`error_for_status()`) and parse errors all return a `502`:
  an HTML error page from `GET /` (FR-3), a JSON error from `GET /api/headlines` (FR-6.5).
- Pass every feed-derived string through the hand-written `escape` helper before it goes into
  HTML (FR-4.1). Put a URL in `href` only if it starts with `http://` or `https://`; otherwise
  render the title as plain text (FR-2.6, FR-4.2).
- Log error details with `eprintln!`.

## Testing
- Use inline RSS and Atom fixture strings, never a live feed.
- For the handler error test, point the state at `http://127.0.0.1:9/` (a closed port).
- The required tests are T-1 … T-10 in requirements §4.1. Add or update a test for each behaviour you change.

## Scope
- Out of scope for good: database, background jobs or timers, accounts, JS frameworks,
  web scraping.
- Ask before: starting a deferred step (multiple feeds, cache, CSS/`askama`), editing
  `docs/requirements.md`, or changing the bind address (`127.0.0.1:3000`) or default feed URL.

## Git
- Commit only source, docs and config. `target/`, `.env` files and `CLAUDE.local.md` stay untracked.
- Use [conventional commit](https://www.conventionalcommits.org/en/v1.0.0/) for MR title or commit 
