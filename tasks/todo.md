# Tasks: Mini News Reader — V1 (parallel lanes)

Plan: [plan.md](plan.md) · Spec: [docs/requirements.md](../docs/requirements.md)

**Commands** (`cargo` lives in `~/.cargo/bin`; add it to `PATH` first):

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo test && cargo clippy -- -D warnings && cargo fmt --check
# Non-test, non-blank line count (NFR-3: target ~40, max 90)
sed '/#\[cfg(test)\]/q' src/main.rs | sed '$d' | grep -cv '^\s*$'
```

Every task's Definition of Done: the three quality gates pass, the task's tests fail
without the change and pass with it, and the commit message cites the FR/T IDs.

**TDD (all tasks from 2 on):** one test at a time, red → green → refactor. Run the test
and see it fail for the expected reason before writing the code. Lanes make two commits:
`test: … (red)` with the failing output in the commit body, then `feat: … (green)`.
Details in [plan.md](plan.md#test-driven-development).

**Lane rules (Tasks 2–4):** work on branch `lane-a`/`lane-b`/`lane-c` from `main`;
push it and open one PR against `main`. Edit only your own `==== lane X ====` regions in
`src/main.rs`. Do not change imports, `AppState`, `Cargo.toml`, `Cargo.lock`, the
`#![allow]` line, marker comments or any function signature. If you need one changed,
stop and report.

---

## Task 0: Base commit of docs and config

**Description:** Worktrees branch from a commit, and the repo has none. Commit
`AGENTS.md`, `CLAUDE.md`, `docs/`, `tasks/`, `Cargo.toml`, `Cargo.lock`, `.gitignore` and
the current `src/main.rs` to `main`, and push `main` to `origin` so lane PRs have a base.
`.claude/`, `.agents/` and `skills-lock.json` stay untracked.

**Acceptance criteria:**
- [x] `git log` shows one commit; `target/`, `.env`, `CLAUDE.local.md` are not tracked.

**Verification:**
- [x] `git status` is clean apart from files you chose to leave untracked

**Dependencies:** None (approved 2026-12-21)

**Files likely touched:** none (git only)

**Estimated scope:** XS

---

## Task 1: Contract skeleton

**Description:** Add the four dependencies and replace `src/main.rs` with the contract
from [plan.md](plan.md#why-parallelizing-a-one-file-app-needs-a-contract): the temporary
`#![allow(dead_code, unused_imports)]`, every `use` line any lane needs, `AppState`, all
signatures with `STUB` bodies, and the six region markers (three in code, three in
`mod tests`). Commit to `main` and push.

**Acceptance criteria:**
- [x] `Cargo.toml` has exactly `axum` 0.8, `tokio` (`macros`, `rt-multi-thread`),
      `reqwest`, `feed-rs`; no dev-dependencies (NFR-1).
- [x] Signatures match the plan; `escape` stub is identity, `is_safe_url` stub returns
      `true`; every stub line is tagged `STUB`.
- [x] Each region is separated from its neighbours by at least one unchanged marker line.

**Verification:**
- [x] `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` pass
- [x] Human approves the signatures (Checkpoint A)

**Dependencies:** Task 0

**Files likely touched:** `Cargo.toml`, `Cargo.lock`, `src/main.rs`

**Estimated scope:** S (2–3 files)

---

## Checkpoint A: contract frozen
- [x] Skeleton committed on `main`; gates pass
- [x] Human approves the signatures before the lanes start

---

## Task 2: Lane A: server, client, handler and 502 page  *(parallel)*

**Description:** In the lane A region: `main` reads `FEED_URL` (default
`https://news.ycombinator.com/rss` when unset or empty), builds one `reqwest::Client`
(5 s timeout, `User-Agent: mini-news-reader/0.1`), routes `GET /` to `index` with
`AppState`, binds `127.0.0.1:3000` and prints the address. `fetch` does `send()` →
`error_for_status()` → `bytes()` with `?`. `index` `match`es fetch and `render`; on any
error it logs with `eprintln!` (what failed + URL) and returns `error_page()`: `502` with
a short HTML page saying `Could not load the feed.` and no details.

**Acceptance criteria:**
- [x] T-7: `#[tokio::test]` calling `index` with state pointing at `http://127.0.0.1:9/`
      returns `502` and a body containing `Could not load the feed.`
- [x] No `unwrap()`/`expect()` outside `main` (FR-3.3).
- [ ] Lane A code ≈ 30 non-blank lines. **Not met:** 54 including markers; realistic floor
      ≈ 45 (rustfmt breaks the builder chains). Merged anyway; the NFR-3 decision is
      tracked in Checkpoint B and PR #5.

**Verification:**
- [x] Red commit: new tests fail for the expected reason (output recorded)
- [x] Green commit: gates pass on branch `lane-a`
- [x] Fresh-context review (Opus 5, effort high) done; Critical/Required findings fixed (test-first) or declined with reason
- [x] PR opened with findings and resolutions listed: [#2](https://github.com/firmannf/mini-news-reader/pull/2)
- [x] PR approved by the user and merged (#2)
- [x] Manual: `cargo run` prints the address; `curl -i http://127.0.0.1:3000/other` → 404
      (do not judge the `/` output: render is still a stub)

**Dependencies:** Task 1

**Files likely touched:** `src/main.rs` (lane A regions only)

**Estimated scope:** XS

---

## Task 3: Lane B: `escape` and `is_safe_url`  *(parallel)*

**Description:** In the lane B region: `escape` replaces `&`, `<`, `>`, `"`, `'` (with
`&` first). `is_safe_url` trims, then accepts only a prefix of `http://` or `https://`
compared case-insensitively.

**Acceptance criteria:**
- [x] Unit tests: `escape("<a href=\"x\">&'")` gives `&lt;a href=&quot;x&quot;&gt;&amp;&#39;`;
      `&` is not double-escaped.
- [x] Unit tests: `is_safe_url` accepts `http://a`, `https://a`, `HTTPS://example.com/a`,
      `"  https://a  "`; rejects `javascript:alert(1)`, `data:text/html,x`, `/relative`,
      `""`, `ftp://a`.
- [x] Lane B code ≈ 12 non-blank lines (12 without the two marker lines, 14 with them).

**Verification:**
- [x] Red commit: new tests fail for the expected reason (output recorded)
- [x] Green commit: gates pass on branch `lane-b`
- [x] Fresh-context review (Opus 5, effort high) done; Critical/Required findings fixed (test-first) or declined with reason
- [x] PR opened with findings and resolutions listed: [#1](https://github.com/firmannf/mini-news-reader/pull/1)
- [x] PR approved by the user and merged (#1)

**Dependencies:** Task 1

**Files likely touched:** `src/main.rs` (lane B regions only)

**Estimated scope:** XS

---

## Task 4: Lane C: `render`  *(parallel)*

**Description:** In the lane C region: parse with `feed_rs::parser::parse`. Emit a full
HTML document with the feed title (or `Mini News Reader`) in `<title>` and `<h1>`, then
a `<ul>` with one `<li>` per entry in feed order. Entry text is the trimmed title, or
`(untitled)` if missing or empty. If the first link's `href` passes `is_safe_url`, wrap
the text in `<a href="…">`; otherwise plain text. Zero entries → `No headlines.` instead
of the `<ul>`. Call `escape` on the feed title, every entry title and every URL; do not
escape anything twice.

**Acceptance criteria:**
- [x] T-1: 2-entry RSS fixture → feed title in `<h1>`, both entries as
      `<a href="…">title</a>`, in fixture order.
- [x] T-2: Atom fixture → feed title and entries as links.
- [x] T-5: entry without a title → `(untitled)`; entry without a link → plain text.
- [x] T-6: zero-entry feed → `No headlines.`; `b"not a feed"` → `Err`.
- [x] Lane C code ≈ 30 non-blank lines (31 without the two marker lines, 33 with them).

**Verification:**
- [x] Red commit: new tests fail for the expected reason (output recorded). Caveat: the
      first red/green pair was written together; the review-fix pair is truly red-first.
- [x] Green commit: gates pass on branch `lane-c` (with lane B's stubs in place)
- [x] Fresh-context review (Opus 5, effort high) done; Critical/Required findings fixed (test-first) or declined with reason
- [x] PR opened with findings and resolutions listed: [#3](https://github.com/firmannf/mini-news-reader/pull/3)
- [x] PR approved by the user and merged (#3)
- [ ] **Open question for the user:** FR-2.6 says "first link", but feed-rs also lists RSS
      `<comments>` and Atom enclosures in `entry.links`. Keep FR-2.6 as written, or amend it
      (PR #3, finding #2)?

**Dependencies:** Task 1

**Files likely touched:** `src/main.rs` (lane C regions only)

**Estimated scope:** XS

---

## Checkpoint B: lanes done
- [x] `lane-a`, `lane-b`, `lane-c` each pass the gates on their own
- [x] `git diff main..lane-X` shows changes only inside that lane's regions
- [x] Each lane: fresh review → findings fixed → PR open → user has reviewed it
      (PRs #2, #3, #1 reviewed, fixed, approved and merged in the order A → C → B)
- [ ] **Open question for the user (NFR-3):** the three lanes together were 109 non-test lines
      against the NFR-3 cap of 90 (lane A is the main cause). After simplifying in PR #5 it is
      **99**. The user said an overshoot (up to 200) is acceptable when 90 cannot be reached
      readably and will decide when reviewing PR #5: accept the overshoot, or amend NFR-3 in
      `docs/requirements.md` (needs the user's approval; not edited).

---

## Task 5: Integrate (A → C → B), T-3/T-4 red then green, cleanup and acceptance

**Description:** Merge PR `lane-a`, then PR `lane-c`, each only after the user approves it (rebase a lane
if it conflicts). On branch `integrate` from `main`, write T-3 and T-4 and run them: with
the stub helpers still in place they must **fail** (raw `<script>`, a `javascript:`
`href`). Commit that as `test: … (red)`. Merge PR `lane-b`, rebase `integrate` onto
`main`, and confirm T-3/T-4 **pass**. Then remove the contract scaffolding (the
`#![allow(...)]` line, unused imports, region markers, `STUB` tags), measure the line
count and simplify if over 90, and run the manual acceptance steps in requirements §4.2.
Then run the same pipeline as the lanes: fresh-context review → fix findings → open
`integrate` as the fourth PR (red/green output and findings in its body) → user review.

**Acceptance criteria:**
- [x] T-3 and T-4 seen failing (output recorded in commit `5e826b3` and PR #5). Lane B was
      already merged, so the red was proven by temporarily stubbing `escape` (identity) and
      `is_safe_url` (`true`) in the working copy only, never committed. Failures: raw
      `<script>`, a `javascript:` href.
- [x] T-3: feed title, entry title and link containing `<script>`, `&`, `"`, `'` come out
      escaped; no raw `<script>` in the output.
- [x] T-4: `javascript:alert(1)` link → plain text, no `href` with `javascript:`;
      `HTTPS://example.com/a` → a link.
- [x] `grep -n 'STUB\|allow(dead_code\|==== lane' src/main.rs` is empty;
      `unwrap()`/`expect()` only in `main` or tests (FR-3.3).
- [ ] Non-test code ≤ 90 lines (NFR-3). **Not met:** 99 (was 109). Overshoot accepted in
      principle by the user; final decision at PR #5 review.
- [x] §4.2 manual steps 1–4 pass, including `FEED_URL=http://127.0.0.1:9/ cargo run`
      → 502 page, error logged, server still running. (Click-through checked with `curl`,
      not in a browser.)

**Verification:**
- [x] T-1 … T-7 and lane B's unit tests pass (28 tests); clippy and fmt pass
- [x] Fresh-context review (Opus 5, effort high) of `integrate` done and findings resolved
      (no Critical; two Required fixed in PR #5)
- [ ] PR [#5](https://github.com/firmannf/mini-news-reader/pull/5) approved by the user
- [ ] Requirements §9 checklist fully ticked (all but the NFR-3 line count)

**Dependencies:** Tasks 2, 3, 4

**Files likely touched:** `src/main.rs`

**Estimated scope:** S

---

## Checkpoint C: V1 complete
- [x] FR-1 … FR-5 implemented; T-1 … T-7 pass offline
- [ ] clippy and fmt clean (done); no contract scaffolding left (done); ≤ 90 non-test lines
      (99, NFR-3 decision pending)
- [x] §4.2 manual acceptance passes
- [ ] Human review and approval before the final commit
