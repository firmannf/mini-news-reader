# Tasks: Mini News Reader — V1 (parallel lanes)

Plan: [plan.md](plan.md) · Spec: [docs/requirements.md](../docs/requirements.md)

**Commands** (`cargo` lives in `~/.cargo/bin`; add it to `PATH` first):

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo test && cargo clippy -- -D warnings && cargo fmt --check
# Non-test, non-blank line count (NFR-3: target ~40, max 200 since FR-6; was 100)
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
- [x] **Open question for the user:** FR-2.6 says "first link", but feed-rs also lists RSS
      `<comments>` and Atom enclosures in `entry.links`. Keep FR-2.6 as written, or amend it
      (PR #3, finding #2)? **Decided 2026-12-21: amend.** FR-2.6 now takes the first article
      link (not a comments link, `rel` missing or `alternate`); tests in branch
      `fix/fr-2-6-article-link`. The fix alone made non-test code 102 lines; at the user's choice
      two comments in `main` were removed, so it is 100, within the NFR-3 cap.

**Dependencies:** Task 1

**Files likely touched:** `src/main.rs` (lane C regions only)

**Estimated scope:** XS

---

## Checkpoint B: lanes done
- [x] `lane-a`, `lane-b`, `lane-c` each pass the gates on their own
- [x] `git diff main..lane-X` shows changes only inside that lane's regions
- [x] Each lane: fresh review → findings fixed → PR open → user has reviewed it
      (PRs #2, #3, #1 reviewed, fixed, approved and merged in the order A → C → B)
- [x] **NFR-3 resolved:** the three lanes together were 109 non-test lines against the old cap
      of 90 (lane A is the main cause). After simplifying in PR #5 it is **99**. At the user's
      request, [PR #7](https://github.com/firmannf/mini-news-reader/pull/7) raises the NFR-3
      cap in `docs/requirements.md` from 90 to 100 (merged), so 99 is within it.

---

## Task 5: Integrate (A → C → B), T-3/T-4 red then green, cleanup and acceptance

**Description:** Merge PR `lane-a`, then PR `lane-c`, each only after the user approves it (rebase a lane
if it conflicts). On branch `integrate` from `main`, write T-3 and T-4 and run them: with
the stub helpers still in place they must **fail** (raw `<script>`, a `javascript:`
`href`). Commit that as `test: … (red)`. Merge PR `lane-b`, rebase `integrate` onto
`main`, and confirm T-3/T-4 **pass**. Then remove the contract scaffolding (the
`#![allow(...)]` line, unused imports, region markers, `STUB` tags), measure the line
count and simplify if over the NFR-3 cap, and run the manual acceptance steps in requirements §4.2.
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
- [x] Non-test code within the NFR-3 cap: **99** lines (was 109). That is over the old cap of 90
      and within the new cap of 100 from PR #7 (merged).
- [x] §4.2 manual steps 1–4 pass, including `FEED_URL=http://127.0.0.1:9/ cargo run`
      → 502 page, error logged, server still running. (Click-through checked with `curl`,
      not in a browser.)

**Verification:**
- [x] T-1 … T-7 and lane B's unit tests pass (28 tests); clippy and fmt pass
- [x] Fresh-context review (Opus 5, effort high) of `integrate` done and findings resolved
      (no Critical; two Required fixed in PR #5)
- [x] PR [#5](https://github.com/firmannf/mini-news-reader/pull/5) approved by the user and merged
- [x] Requirements §9 checklist fully ticked (PRs #5, #6 and #7 merged; ticked in the
      Checkpoint C PR, branch `docs/checkpoint-c`)

**Dependencies:** Tasks 2, 3, 4

**Files likely touched:** `src/main.rs`

**Estimated scope:** S

---

## Checkpoint C: V1 complete
- [x] FR-1 … FR-5 implemented; T-1 … T-7 pass offline
- [x] clippy and fmt clean; no contract scaffolding left; non-test lines within the NFR-3 cap
      (99 ≤ 100; PR #7 merged)
- [x] §4.2 manual acceptance passes
- [x] Human review and approval before the final commit (the user's approval and merge of
      the Checkpoint C PR, branch `docs/checkpoint-c`)

### Checkpoint C results (2026-12-21, merged `main` at `763a5be`)

Preconditions: PRs #5 (`integrate`), #7 (NFR-3 cap 90 → 100) and #6 (tasks status) are merged.

| Check | Result |
|---|---|
| `cargo test` | 28 passed, 0 failed (T-1 … T-7 all present) |
| `cargo clippy -- -D warnings` | exit 0, no warnings |
| `cargo fmt --check` | exit 0 |
| Non-test lines (NFR-3) | 99 (cap 100) |
| `grep -n 'STUB\|allow(\|==== \|CONTRACT' src/main.rs` | no matches |
| `unwrap()`/`expect()` (FR-3.3) | only in `main` (lines 23, 30, 31, 32) and tests |
| `Cargo.toml` (NFR-1) | axum 0.8, tokio (macros, rt-multi-thread), reqwest, feed-rs; no dev-dependencies |
| Code files (NFR-2) | `src/main.rs` only |

T-id → test:

| ID | Test(s) |
|---|---|
| T-1 | `rss_renders_title_and_entries_in_order` |
| T-2 | `atom_renders_title_and_entries_as_links` |
| T-3 | `feed_and_entry_titles_are_escaped`, `link_url_is_escaped` |
| T-4 | `javascript_link_is_plain_text`, `uppercase_https_link_is_a_link` |
| T-5 | `missing_or_blank_title_shows_untitled`, `entry_without_link_is_plain_text` |
| T-6 | `feed_with_no_entries_says_no_headlines`, `bytes_that_are_not_a_feed_are_an_error` |
| T-7 | `index_returns_502_when_fetch_fails` |

§4.2 manual acceptance:

1. `cargo run` printed `Listening on http://127.0.0.1:3000`. Pass.
2. `GET /` → `200`, `content-type: text/html; charset=utf-8`, `<h1>Hacker News</h1>`, 30 live
   headlines. Pass.
3. Click-through in the preview browser: clicking "Formal Methods Theater" opened
   `https://buttondown.com/hillelwayne/archive/formal-methods-theater/` in the same tab. Pass.
4. `FEED_URL=http://127.0.0.1:9/ cargo run`: `GET /` → `502` with `Could not load the feed.`;
   stderr logged `fetch http://127.0.0.1:9/: error sending request for url (http://127.0.0.1:9/)`;
   a second request also got `502`, so the server kept running. Pass.

Also: `GET /other` → `404` in both runs. All servers were stopped afterwards.

Open at Checkpoint C, decided afterwards: the lane C question on FR-2.6 "first link" vs
feed-rs listing RSS `<comments>` and Atom enclosures in `entry.links` (Task 4). FR-2.6 was
amended to "first article link" and fixed in PR #10 (see Task 4).

---

## Task 6: JSON headlines endpoint `GET /api/headlines` (FR-6)

**Description:** Requested by the user on 2026-12-21, after V1. Add `GET /api/headlines`
returning the same headlines as `GET /` as JSON:
`{"title":"…","headlines":[{"title":"…","url":"…"|null}]}`. Decisions made by the user:
path `/api/headlines`, JSON written by hand (no `serde`, NFR-1), NFR-3 cap raised to 200.
Requirements updated first (FR-1.2, new FR-6, NFR-3, NFR-7, T-8 … T-10, §4.2 step 5).
Branch `feat/json-headlines`, [PR #11](https://github.com/firmannf/mini-news-reader/pull/11).

Code: a pure `parse` step picks titles and safe links once, shared by `render` and the new
`render_json`; a `load` helper does fetch → render → log for both handlers; a hand-written
`json_escape` puts `\` before `"`/`\` and writes control characters as `\u00XX`.

**Acceptance criteria:**
- [x] T-8: RSS fixture → exact JSON document in feed order; zero entries → `"headlines":[]`.
- [x] T-9: no link, `javascript:` link and comments-only link → `"url":null`; fallback titles
      apply; feed text is JSON-escaped and not HTML-escaped. `json_escape` unit tests.
- [x] T-10: JSON handler pointed at `http://127.0.0.1:9/` → `502`,
      `content-type: application/json`, body exactly `{"error":"Could not load the feed."}`.
- [x] `GET /` output unchanged: the 30 existing tests pass without edits.
- [x] No `unwrap()`/`expect()` outside `main` and tests (FR-3.3); no new crates (NFR-1).
- [x] Non-test code within the NFR-3 cap: **164** lines (cap 200; was 100 before FR-6).

**Verification:**
- [x] `cargo test`: 38 passed (30 existing + 8 new); clippy and fmt clean
- [x] Mutation check: making `json_escape` not escape `"`/`\` fails 2 tests; restored → green
- [ ] Red first. **Not met:** the code was written before T-8 … T-10, so they were never seen
      failing for real; the mutation check above is the substitute.
- [ ] Fresh-context review (Opus 5, effort high). **Partly met:** a five-axis review
      (`/code-review-and-quality`) ran in the authoring session, not in a fresh context. It
      found no Critical issues; all its findings are fixed on the branch:
      - Required: the curl check had not run, and 2 of 8 mutations survived (route path typo,
        JSON success status). Unit tests cannot reach the router or the success path without a
        live feed; the §4.2 step 5 run below covers both.
      - Required: docs out of step with the code. AGENTS.md said every error is a 502 *HTML*
        page; NFR-7 and AGENTS.md said fetching stays "in the handler"; requirements §7 showed
        the removed `error_page()`. All three now describe `load` and the JSON error.
      - Optional: `Vec<(String, Option<String>)>` replaced by a named `Headline { title, url }`.
      - Nit: the `load` comment moved from above `type Render` to above `fn load`.
- [x] §4.2 step 5 (2026-12-21, branch `feat/json-headlines`): `GET /api/headlines` → `200`,
      `content-type: application/json`, valid JSON with 30 headlines, the same 30 as `GET /`.
      With `FEED_URL=http://127.0.0.1:9/`: `502`, `content-type: application/json`,
      `{"error":"Could not load the feed."}`, the fetch error only in stderr, and a second
      request also `502` (server kept running). `GET /other` → `404`. Servers stopped afterwards.
- [x] PR opened: [#11](https://github.com/firmannf/mini-news-reader/pull/11)
- [x] PR approved by the user and merged: [#11](https://github.com/firmannf/mini-news-reader/pull/11),
      squash-merged to `main` as `dbe2d75`. Re-checked on `main` at `dbe2d75`: 38 tests pass,
      clippy and fmt clean, 164 non-test lines (cap 200).

Merged with two items not met, both by the user's choice to merge: red-first (tests written
after the code) and an independent fresh-context review (only a same-session review ran).

**T-id → test:**

| ID | Test(s) |
|---|---|
| T-8 | `rss_renders_as_json_in_feed_order`, `feed_with_no_entries_renders_empty_json_list` |
| T-9 | `json_url_is_null_without_a_safe_article_link`, `json_escapes_feed_text_without_html_escaping`, `json_escape_escapes_quote_and_backslash`, `json_escape_writes_control_characters_as_unicode_escapes`, `json_escape_leaves_html_and_non_ascii_alone` |
| T-10 | `headlines_json_returns_502_json_when_fetch_fails` |

Note: feed-rs percent-encodes `"` in link URLs (`%22`), so a quote never reaches
`json_escape` through a link; quote escaping is covered by the `json_escape` unit tests.

**Dependencies:** Checkpoint C (V1 complete)

**Files likely touched:** `src/main.rs`, `docs/requirements.md`, `README.md`, `AGENTS.md`

**Estimated scope:** S
