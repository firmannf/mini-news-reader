# Implementation Plan: Mini News Reader — V1 (parallel lanes)

Source spec: [docs/requirements.md](../docs/requirements.md) (approved 2026-12-21)

## Overview

Build a single-file Rust + Axum app (`src/main.rs`) that serves one route, `GET /`, on
`127.0.0.1:3000`. Each request fetches one RSS/Atom feed (from `FEED_URL`, default Hacker
News) with a shared `reqwest::Client`, parses it with `feed-rs` inside a pure
`render(&[u8])` function, and returns an HTML list of headlines. Any fetch or parse failure
returns a generic `502` page and logs the details with `eprintln!`. Done means FR-1 … FR-5,
tests T-1 … T-7, clean clippy/fmt, ≤ 90 non-test lines and the §4.2 manual checks.

This version of the plan is shaped for **parallel work**: a short sequential contract
task, then three lanes that run at the same time in separate git worktrees, then a
sequential integration task.

## Starting state

- `Cargo.toml` has no dependencies; `src/main.rs` is "Hello, world!".
- No commits yet; everything is untracked. Worktrees need a base commit (Task 0).
- `cargo` 1.100.1 is installed at `~/.cargo/bin` but is **not on `PATH`** in a
  non-interactive shell. Use `export PATH="$HOME/.cargo/bin:$PATH"` first.

## Why parallelizing a one-file app needs a contract

All code must live in `src/main.rs` (NFR-2), so the lanes edit the same file. Following
the skill's rule "features that share an API contract: define the contract first, then
parallelize", Task 1 fixes:

1. **Every signature** the lanes share, so no lane waits for another's implementation.
2. **Every `use` line and dependency**, so no lane edits the imports or `Cargo.toml`
   (the usual merge hotspots).
3. **One marked region per lane** in the code and in the test module. Git merges changes
   in separate hunks cleanly; the marker comments are the unchanged lines that keep the
   lanes' hunks apart.
4. **Stub bodies** that compile, so each lane builds and tests on its own.

```rust
#![allow(dead_code, unused_imports)] // CONTRACT: removed in Task 5
use ...; // every import any lane needs

#[derive(Clone)]
struct AppState { client: reqwest::Client, feed_url: String }

// ==== lane A: server ====
#[tokio::main] async fn main() {}                                   // STUB
async fn fetch(app: &AppState) -> Result<axum::body::Bytes, reqwest::Error>   // STUB
async fn index(State(app): State<AppState>) -> (StatusCode, Html<String>)     // STUB
fn error_page() -> (StatusCode, Html<String>)                                 // STUB

// ==== lane B: safety helpers ====
fn escape(s: &str) -> String          { s.to_string() } // STUB: identity
fn is_safe_url(url: &str) -> bool     { true }          // STUB: accept all

// ==== lane C: render ====
fn render(bytes: &[u8]) -> Result<String, feed_rs::parser::ParseFeedError> // STUB

#[cfg(test)]
mod tests {
    use super::*;
    // ==== lane A tests ====
    // ==== lane B tests ====
    // ==== lane C tests ====
}
```

The stubs for lane B are chosen so lane C's tests pass without lane B's work:
identity `escape` is harmless for fixtures without special characters, and an
accept-all `is_safe_url` still lets lane C test the "no link → plain text" path.
Every stub is tagged `STUB` so Task 5 can find leftovers with `grep`.

**The stubs are insecure** (no escaping, any URL accepted). That is acceptable only
because nothing is run against a live feed or committed to `main` until Task 5 has
merged lane B and passed T-3/T-4.

## Architecture Decisions

- **Pure rendering boundary** (NFR-7): `render(&[u8]) -> Result<String, ParseFeedError>`.
  This is also what makes lane C independent of lane A.
- **Handler owns I/O and error mapping** (FR-3): `fetch` = `send()` →
  `error_for_status()` → `bytes()` with `?`; `index` `match`es fetch and render and maps
  any `Err` to `error_page()` (`502`, `Could not load the feed.`), logging with the URL.
- **Handler returns `(StatusCode, Html<String>)`** (requirements §7). T-7 calls
  `index(State(..))` directly and uses `into_response()` + `axum::body::to_bytes`.
- **Cross-cutting tests run after the merge.** T-3 and T-4 test `escape`/`is_safe_url`
  *through* `render`, so they need lanes B and C together and live in Task 5. Lane B
  covers the helpers with direct unit tests.
- **Dependencies** (NFR-1): exactly `axum = "0.8"`, `tokio` (`macros`, `rt-multi-thread`),
  `reqwest`, `feed-rs`, all added in Task 1. These are named by the spec, so adding them
  is not a "new crate" needing approval. No lane touches `Cargo.toml` or `Cargo.lock`.
- **Line budget** (NFR-3, max 90 non-test lines): lane A ≈ 30, lane B ≈ 12,
  lane C ≈ 30, shared ≈ 10. Markers and the `allow` are removed in Task 5.

## Dependency graph

```
Task 0  base commit (docs/config)
  └── Task 1  contract skeleton (deps, imports, signatures, stubs, regions)
        ├── Task 2  lane A: server + errors        ── T-7         ┐
        ├── Task 3  lane B: escape + is_safe_url   ── unit tests  ├─ parallel, own worktrees
        └── Task 4  lane C: render                 ── T-1,2,5,6   ┘
              └── Task 5  integrate: merge A,B,C · T-3, T-4 · cleanup · §4.2
```

## Task List

Detailed tasks with acceptance criteria are in [todo.md](todo.md).

### Phase 0: Contract (sequential)
- [x] Task 0: Base commit of docs and config (needs your OK to commit)
- [x] Task 1: Contract skeleton in `src/main.rs` + dependencies

### Checkpoint A: contract frozen
- [x] Skeleton builds; clippy and fmt pass; human approves the signatures

### Phase 1: Parallel lanes (one worktree and one agent each)
- [ ] Task 2: Lane A: server, client, `FEED_URL`, handler, 502 page (FR-1, FR-3, FR-5; T-7)
- [ ] Task 3: Lane B: `escape` and `is_safe_url` (FR-4; helper unit tests)
- [ ] Task 4: Lane C: `render` (FR-2.2–2.7; T-1, T-2, T-5, T-6)

### Checkpoint B: lanes done
- [ ] Each lane branch passes test/clippy/fmt on its own and touched only its regions

### Phase 2: Integration (sequential)
- [ ] Task 5: Merge lanes, add T-3/T-4, remove contract scaffolding, manual acceptance

### Checkpoint C: V1 complete
- [ ] Every box in requirements §9 is checked; human review before the final commit

## How the lanes are run

- Each lane is a subagent started with `isolation: "worktree"`, branching from the
  Task 1 commit (`lane-a`, `lane-b`, `lane-c`). All three start in the same message.
- Each lane prompt gives: the lane's task from `todo.md`, the contract above, and the
  rules **"edit only your own regions; do not touch imports, `AppState`, `Cargo.toml`,
  other lanes' regions or markers; do not change a signature (stop and report instead)"**.
- Each lane commits on its branch, citing its FR/T IDs, pushes it and opens **one PR per
  lane** against `main` (`origin` = `github.com/firmannf/mini-news-reader`). The PR body
  lists the FR/T IDs it covers and the lane's line count.
- Task 5 merges the PRs in order A → B → C. Because the lanes touch separate regions, each
  should merge without conflicts; if one conflicts, rebase that lane branch on `main`.
  T-3/T-4 and the cleanup land in a fourth PR (`integrate`).

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Merge conflicts in the shared file | High | Imports, deps and signatures frozen in Task 1; marker lines between regions; lanes forbidden from touching others' regions. |
| A lane needs a signature change | Med | Lane stops and reports; the contract is amended on `main` and the other lanes rebase. |
| Stubs hide integration bugs (e.g. lane C double-escapes, or forgets to call `is_safe_url`) | Med | T-3 and T-4 run only after the merge, in Task 5, end to end through `render`. |
| Insecure stubs reach a live run | Med | No `cargo run` against a live feed until Task 5; `grep STUB` must be empty before the final commit. |
| Crates don't compile together on edition 2024 | High | Task 1 adds all four and runs `cargo build` before any lane starts. |
| `feed-rs` field shapes differ from assumptions | Med | Lane C writes T-1 against a real fixture first. |
| Lanes together exceed 90 lines (NFR-3) | Med | Per-lane budget above; each lane reports its count; Task 5 simplifies if needed. |
| Overhead outweighs the gain | Low | Accepted: the point is to exercise the skill's parallel workflow. Sequentially this is ~5 XS tasks. |
| `cargo` not on `PATH` for agents | Low | Lane prompts include the `export PATH` line. |

## Decisions (2026-12-21)

- Task 0 commits docs, config, `tasks/` and `src/` to `main` and pushes it to `origin`.
  `.claude/`, `.agents/` and `skills-lock.json` stay untracked.
- One PR per lane, plus an integration PR.
