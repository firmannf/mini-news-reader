# Implementation Plan: Mini News Reader — V1 (parallel lanes)

Source spec: [docs/requirements.md](../docs/requirements.md) (approved 2026-12-21)

## Overview

Build a single-file Rust + Axum app (`src/main.rs`) that serves one route, `GET /`, on
`127.0.0.1:3000`. Each request fetches one RSS/Atom feed (from `FEED_URL`, default Hacker
News) with a shared `reqwest::Client`, parses it with `feed-rs` inside a pure
`render(&[u8])` function, and returns an HTML list of headlines. Any fetch or parse failure
returns a generic `502` page and logs the details with `eprintln!`. Done means FR-1 … FR-5,
tests T-1 … T-7, clean clippy/fmt, ≤ 100 non-test lines (NFR-3, raised from 90 in PR #7) and the §4.2 manual checks.

This version of the plan is shaped for **parallel work**: a short sequential contract
task, then three lanes that run at the same time in separate git worktrees, then a
sequential integration task.

After V1, [Phase 3](#phase-3-after-v1) extends it: Task 6 adds a second route,
`GET /api/headlines` (FR-6; tests T-8 … T-10), and raises the NFR-3 cap to 200 lines. The V1
target above is kept as it was planned.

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
#![allow(dead_code, unused_imports, unused_variables)] // CONTRACT: removed in Task 5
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
- **Line budget** (NFR-3, max 100 non-test lines; was 90 until PR #7): lane A ≈ 30, lane B ≈ 12,
  lane C ≈ 30, shared ≈ 10. Markers and the `allow` are removed in Task 5.

## Dependency graph

```
Task 0  base commit (docs/config)
  └── Task 1  contract skeleton (deps, imports, signatures, stubs, regions)
        ├── Task 2  lane A: server + errors        ── T-7         ┐
        ├── Task 3  lane B: escape + is_safe_url   ── unit tests  ├─ parallel, own worktrees
        └── Task 4  lane C: render                 ── T-1,2,5,6   ┘
              └── Task 5  integrate: merge A, C · T-3/T-4 red · merge B · green · cleanup · §4.2
```

## Task List

Detailed tasks with acceptance criteria are in [todo.md](todo.md).

### Phase 0: Contract (sequential)
- [x] Task 0: Base commit of docs and config
- [x] Task 1: Contract skeleton in `src/main.rs` + dependencies

### Checkpoint A: contract frozen
- [x] Skeleton builds; clippy and fmt pass; human approves the signatures

### Phase 1: Parallel lanes (one worktree and one agent each)
- [x] Task 2: Lane A: server, client, `FEED_URL`, handler, 502 page (FR-1, FR-3, FR-5; T-7), merged as #2
- [x] Task 3: Lane B: `escape` and `is_safe_url` (FR-4; helper unit tests), merged as #1
- [x] Task 4: Lane C: `render` (FR-2.2–2.7; T-1, T-2, T-5, T-6), merged as #3

### Checkpoint B: lanes done
- [x] Each lane branch passes test/clippy/fmt on its own and touched only its regions
- [x] Each lane reviewed by a fresh reviewer, findings fixed, PR open and approved by the user
      (PRs #2 (A), #3 (C), #1 (B) reviewed, fixed, approved and merged in that order A → C → B)

### Phase 2: Integration (sequential)
- [x] Task 5: Merge A and C, write T-3/T-4 (red), merge B (green), remove scaffolding, manual acceptance
      (done on branch `integrate`, merged as PR #5; see "Phase 2 outcome" below)

### Checkpoint C: V1 complete
- [x] Every box in requirements §9 is checked; human review before the final commit
      (PRs #5, #6, #7 merged; verified on `main` at `763a5be`: 28 tests, clippy and fmt clean,
      99 non-test lines ≤ 100, §4.2 passed including a browser click-through; results in
      [todo.md](todo.md#checkpoint-c-results-2026-12-21-merged-main-at-763a5be); human review is
      the Checkpoint C PR, branch `docs/checkpoint-c`)
- [x] FR-2.6 "first link" vs feed-rs listing RSS `<comments>` and Atom enclosures in
      `entry.links` (lane C, PR #3 finding #2): decided 2026-12-21 to amend FR-2.6 to "first
      article link" (branch `fix/fr-2-6-article-link`). Non-test code is 100 lines, within the
      NFR-3 cap, after removing two comments in `main`.

### Phase 3: After V1
- [x] Task 6: JSON endpoint `GET /api/headlines` (FR-6; T-8, T-9, T-10), merged as
      [PR #11](https://github.com/firmannf/mini-news-reader/pull/11) (`main` at `dbe2d75`).
      Gates pass on `main` (38 tests, 164 non-test lines ≤ 200); §4.2 step 5 passed live; a
      same-session five-axis review's findings were all fixed before the merge. Not met: a
      fresh-context review, and red-first (tests were written after the code; a mutation check
      stands in). Details in [todo.md](todo.md).

## Test-driven development

Every lane and Task 5 work red → green → refactor, one test at a time:

1. **Red:** write one test, run `cargo test`, confirm it fails *for the expected reason*.
2. **Green:** write the smallest code that makes it pass.
3. **Refactor:** tidy while green (fmt, clippy), then take the next test.

The contract stubs give every first test a real red: lane A's T-7 and lane C's T-1 panic
on `todo!()`; lane B's unit tests fail their assertions against the identity `escape` and
accept-all `is_safe_url`.

**Evidence in history:** each lane makes two commits, `test: … (red)` with the failing
tests (failing output quoted in the commit body), then `feat: … (green)` with the
implementation and all gates passing. The PR body repeats the red and green output.

**T-3/T-4 get a real red through the merge order A → C → B.** With A and C merged,
`render` is real but `escape`/`is_safe_url` are still stubs, so T-3 (raw `<script>`) and
T-4 (`javascript:` in an `href`) fail. Merging B turns them green. Merging B last means
T-3/T-4 would otherwise have been written after the fact and never seen to fail.

## How the lanes are run

- **Who starts them:** the thread running Phase 1, with three `delegate_task` calls in one
  message, each with its own worktree (`isolation: "worktree"`), branching from `main`
  at the Task 1 commit. Branches: `lane-a`, `lane-b`, `lane-c`. No polling: wait for
  the completion notices.
- **Model (pinned, user decision 2026-12-21):** every implementation `delegate_task`
  (the three lanes, and any agent fixing a large review finding) sets
  `target: { provider: claudeAgent, model: claude-sonnet-5-5, options: { effort: "high" } }`.
  Do not let them inherit the parent thread's model.
- **Briefs are self-contained.** A child does not see the planning conversation. Each
  brief gives: the lane's task text from `todo.md`, the contract above, the TDD steps
  above, the lane rules from `todo.md`, the commands (with `export PATH=...`), and what to
  report (branch, red and green SHAs, gate results, lane line count).
- **Skills are not in the worktree.** `.claude/` is untracked, so a worktree has no
  `.claude/skills/`. Inline the TDD steps in the brief and, optionally, point to
  `/Users/firmannf/PersonalProjects/mini-news-reader/.claude/skills/test-driven-development/SKILL.md`.
- **Stop rule:** a lane that needs a signature, import or `Cargo.toml` change stops and
  reports instead of making it. The contract is amended on `main` and lanes rebase.
- **After each lane: review → fix → PR → human review.** As each lane reports back, the
  parent thread runs this pipeline for it (lanes can move through it independently):
  1. **Scope check:** `git diff main..lane-X` touches only that lane's regions.
  2. **Review:** a *new* `delegate_task` reviewer with fresh context (it is not the lane
     agent and has not seen its reasoning). See "Review step" below.
  3. **Fix the findings** on the lane branch, test-first: a finding about behaviour gets a
     failing test (`test: … (red)`) before the fix (`fix: … (green)`). The parent fixes
     small findings itself; a large one goes to a new `delegate_task` on that branch. Any
     Critical finding gets a second, new reviewer on the fixed branch.
  4. **Open the PR** against `main` (`origin` = `github.com/firmannf/mini-news-reader`;
     `gh` is not installed, so use T3's pull-request tool) and link it. The PR body lists
     the FR/T IDs, red/green output, line count, and each review finding with how it was
     resolved (fixed in `<sha>`, or declined with the reason).
  5. **Human review:** the user reviews the PR on GitHub. Nothing merges without the
     user's approval.
- **Merging (Task 5):** A → C → B, each only after the user has approved its PR. If one conflicts, rebase
  that lane on `main`. T-3/T-4 and the cleanup land in a fourth PR (`integrate`).

## Phase 2 outcome (2026-12-21)

All three lanes were merged (A → C → B) before Task 5 started, so T-3/T-4 could not get their
red from the merge order as planned. Instead the `integrate` agent proved the red by
temporarily replacing `escape` with identity and `is_safe_url` with `true` in the working
copy only (never committed), saw T-3/T-4 fail for the expected reasons (raw `<script>`, a
`javascript:` href), restored the real helpers, and quoted both runs in the commit body and
PR #5. The plan's merge-order trick is therefore not needed again; the stub-and-restore
check is the fallback when the helpers are already merged.

- `integrate` ([PR #5](https://github.com/firmannf/mini-news-reader/pull/5)): T-3/T-4 added,
  scaffolding removed, `render` simplified, 28 tests, clippy and fmt clean.
- Review (Opus 5, effort high): no Critical findings; two Required findings (missing `<ul>`
  assertion, escaping hidden behind a misleading helper name) fixed in PR #5.
- Non-test lines: 109 on main → 99. NFR-3 said max 90; at the user's request
  [PR #7](https://github.com/firmannf/mini-news-reader/pull/7) raises it to 100 in
  `docs/requirements.md` (merged), so 99 is within the cap.
- §4.2 manual acceptance passed. Click-through was checked with `curl`, not in a browser.

## Review step

Who: a fresh-context reviewer started with `delegate_task` by the parent thread, one per
lane and one for `integrate`. Lanes cannot start it themselves: they are already
subagents, and nested review is not supported (`doubt-driven-development`).

**Model (pinned, user decision 2026-12-21):** every review `delegate_task` sets
`target: { provider: claudeAgent, model: claude-opus-5, options: { effort: "high" } }`.
Do not let reviewers inherit the parent thread's model. The point is a second opinion
from a different model: implementation agents run Sonnet 5.5 (see "How the lanes are
run"). Any re-review after a Critical fix uses the same pinned
reviewer model.

The reviewer gets only the **artifact and the contract**, not the journey:
- the diff `main..lane-X` (or `main..integrate`) and the resulting `src/main.rs`;
- the FR/NFR/T IDs the lane covers, the requirements sections for them, and the contract
  above;
- the review method from `code-review-and-quality` (correctness, readability,
  architecture, security, performance), written into the brief because `.claude/skills/`
  is not in the worktree;
- an adversarial instruction: *find what is wrong, do not approve*; issues only, each rated
  Critical / Required / Optional / Nit, with file:line and a concrete failure scenario.

Focus per lane:
- **A:** no `unwrap()`/`expect()` in request handling (FR-3.3); every error path returns
  502 with no details and logs with the URL (FR-3.2); client built once with timeout and
  User-Agent (FR-5); `FEED_URL` empty handled (FR-1.3).
- **B:** `&` escaped first and never twice; all five characters; scheme check trims and is
  case-insensitive; rejects `javascript:`, `data:`, relative and empty (FR-4).
- **C:** every feed string escaped exactly once, `is_safe_url` called for every link,
  `(untitled)` and trimming, `No headlines.`, entry order (FR-2); tests are meaningful
  (would they catch a regression?).
- **integrate:** T-3/T-4 really saw red; no scaffolding left; ≤ 100 lines (NFR-3); nothing in the
  final file contradicts the requirements.

The reviewer does not edit code. Critical and Required findings must be fixed or
explicitly declined with a reason in the PR; Optional and Nit are the parent's call.

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Merge conflicts in the shared file | High | Imports, deps and signatures frozen in Task 1; marker lines between regions; lanes forbidden from touching others' regions. |
| A lane needs a signature change | Med | Lane stops and reports; the contract is amended on `main` and the other lanes rebase. |
| Stubs hide integration bugs (e.g. lane C double-escapes, or forgets to call `is_safe_url`) | Med | T-3 and T-4 run end to end through `render` in Task 5, red before B merges and green after. |
| Insecure stubs reach a live run | Med | `main` holds stub helpers between merging C and merging B; don't `cargo run` against a live feed until B is merged. |
| Lane agent marks its own homework | Med | Fresh-context reviewer per lane before the PR; the user reviews every PR before merge. |
| Tests written after the code (not real TDD) | Med | Two commits per lane (red, then green); merge order A → C → B gives T-3/T-4 a real red. |
| Crates don't compile together on edition 2024 | High | Task 1 adds all four and runs `cargo build` before any lane starts. |
| `feed-rs` field shapes differ from assumptions | Med | Lane C writes T-1 against a real fixture first. |
| Lanes together exceed the NFR-3 cap (90, now 100) | Med | Per-lane budget above; each lane reports its count; Task 5 simplifies if needed. |
| Overhead outweighs the gain | Low | Accepted: the point is to exercise the skill's parallel workflow. Sequentially this is ~5 XS tasks. |
| `cargo` not on `PATH` for agents | Low | Lane prompts include the `export PATH` line. |

## Decisions (2026-12-21)

- Task 0 commits docs, config, `tasks/` and `src/` to `main` and pushes it to `origin`.
  `.claude/`, `.agents/` and `skills-lock.json` stay untracked.
- One PR per lane, plus an integration PR.
- Contract signatures approved; work test-first (TDD); merge order A → C → B.
- Phase 1 is started from a separate T3 Code thread, not the planning thread.
- Per lane and for `integrate`: fresh-context review → fix findings → open PR → the user
  reviews the PR → merge only after the user approves.
- Implementation agents (lanes, large fixes) run **Claude Sonnet 5.5, effort high**;
  reviewers run **Claude Opus 5, effort high**, so review is a different model's second
  opinion.
