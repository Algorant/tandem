---
id: task-131
uid: 2c889c4a-94aa-463b-80de-a11ffea8f8e8
type: task
kind: "research"
title: "Map what protects a Tandem release before the unit-test cutover"
references: ["herdra:task-434", "herdra:task-434-2"]
tags: ["config"]
accord:
  status: "accepted"
  claimedAt: "2026-12-12T06:10:31Z"
  deliveredAt: "2026-12-12T06:10:31Z"
  summary: "Release-path map for the unit-test cutover (TD-02/TD-04): read-only, no tests removed"
  evidence: ["Scout report verified: 320 in-source unit tests (205 TUI), 77 e2e tests in 11 tests/ files, all 11 drive CARGO_BIN_EXE_tandem; just release runs cargo test --release (justfile:152), dev-check runs cargo test (dev.sh:102); AGENTS.md:174-175 and :214 conflict; no e2e covers the ask-close refusal."]
  updatedAt: "2026-12-12T06:10:31Z"
createdAt: "2026-12-12T06:07:23Z"
updatedAt: "2026-12-12T06:10:31Z"
assignee: "tandem-ceph"
archivedAt: "2026-12-12T06:10:31Z"
resolution:
  outcome: "completed"
  note: "Read-only research delivered to the Audit checklist responses manus; no tests removed."
---

## Description


## Description

Read-only prep for audit finding TD-02 (approved in principle: remove the in-source unit tests). Execution task for herdra:task-434, stage herdra:task-434-2. Algorant chose to prepare release checks separately before any test removal. No removals in this task.

## Questions

- What `just release` (justfile cargo test --release) and `just dev-check` run.
- Which checks still protect a release if the ~320 in-source unit tests go.
- Confirm the 11 files under tandem/tests/ run through the real binary and stay.
- AGENTS.md guidance (around lines 174 and 214) that conflicts with the cutover.
- The smallest safe cutover plan: TD-02, then TD-04 (dead-code allows).

Evidence reported to the Audit checklist responses manus (t5w4).

## Findings

The 320 in-source unit tests are the only gate for the TUI and for several protocol rules. The 11 tests/ files all run the real binary and would stay; no release step is a real-system TUI check.

All findings are observed code unless marked "inference". I changed nothing in the repo; dead-code probing was done in a /tmp copy.

## 1. What the checks run
**`just release VERSION`** (justfile:94-215). Each pre-publish step is listed with what it catches:
- Argument and state guards (:98-141). They reject a version that isn't bare semver, a non-main branch, a dirty tree, an existing tag, and a missing `mise` or a `cargo-dist` version mismatch against `dist-workspace.toml`. They do not test code.
- `release_checks.sh notes` (justfile:143) needs exactly one non-empty `## VERSION` section in RELEASES.md (release_checks.sh:21-53).
- `release_checks.sh cargo` (:144) needs the `tandem/Cargo.toml` version to equal the requested one (release_checks.sh:55-59).
- `dist manifest … --allow-dirty` followed by `release_checks.sh manifest` (:145-146) confirms the curated notes appear in the cargo-dist announcement body (release_checks.sh:61-66).
- From `cd tandem`:
  - `cargo fmt --check` (:149) catches formatting drift.
  - `cargo test --release` (:152) runs the unit tests and the 11 tests/ files, both under the release profile. That profile has debug-assertions and overflow-checks on (Cargo.toml `[profile.release]`).
  - `cargo build --release` (:153) catches release compile errors.
  - `cargo build --profile dist` (:154) catches errors in the shipped profile (thin LTO, assertions off).
  - `cargo clippy --all-targets --all-features -- -D warnings` (:155) catches lints and unused code in non-test and test targets.
  - `cargo run -- --version` (:156) is a minimal boot check.
- From `cd ../site`: `bun install --frozen-lockfile`, `bun run build`, `bun run check:links` and `bun audit --audit-level=high` (:158-161). They catch docs build breaks, broken built-site links and high-severity dependency advisories.
- `git diff --check` (:163) catches whitespace errors.
- Then it tags, pushes (:164-166), waits for the GitHub "Release" workflow, and runs `release_checks.sh published` (:178-212). That check rejects a draft or prerelease, missing curated notes, and missing or empty expected assets (release_checks.sh:68-83).
- `just release` does not run `dev-check`, `scripts/tests/test_dev.sh`, or `test-release-checks` (justfile:16). `.github/workflows` contains no `cargo test`; the grep found none.

**`just dev-check`** (justfile:53-54) runs `./scripts/dev.sh check`. In `check` mode:
- `cargo test --manifest-path …` in the debug profile (dev.sh:102).
- `cargo clippy … --all-targets --all-features -- -D warnings` (dev.sh:104).
- `scripts/tests/test_dev.sh` (dev.sh:105). It runs `just dev-sandbox` twice and checks that:
  - the sandboxes are independent;
  - each is a 1-commit Git repo with a clean status and no tracked `.tandem`;
  - `show` and `assignment` output is right;
  - the real project's HEAD, index and records are unchanged;
  - the `just dev` and `just dev-project` routing is right.
- `build()` makes a release binary (dev.sh:35-42). The default branch then creates a seeded sandbox through the real CLI (dev.sh:44-71).
- `smoke()` (dev.sh:73-91, called at :131-134) checks that:
  - an assignment definition token is stable across a milestone claim and a task claim;
  - a claim returns `recordWritten` with `sync.status == pending`;
  - source HEAD does not move and the tree stays clean;
  - `refs/tandem/pending` exists and the `tandem-actor-id` file exists;
  - delivery without evidence fails and the task stays `ready`.
- It never opens the TUI.

## 2. Test counts
**In-source `#[test]`: 320 total.** The rest of the per-file list is below this paragraph. The last count was 55 `cfg(test)` attributes and zero other test attributes. In every file with tests, the first `#[test]` comes after the first `cfg(test)`. Subtotals are TUI 205 and non-TUI 115.
- src/app: accord 6, assignment 2, decisions 5, error 1, links 9, queries 2, review_contract_tests 1, rules 1, tasks 8.
- src/cli: parse 4.
- src/project: events 6, frontmatter 3, migrate 5, mod 10, rules_contract_tests 1, sync 3, write 2.
- src/protocol: accord 6, assignment 4, config 1, diagnostic 8, document 3, event 1, hierarchy 2, ids 7, links 5, merge 5, workflow 4.
- src/tui: bindings 1, board/mod 3, decisions 6, editor 2, **mod 136**, logs 13, rules 14, terminal 4, theme 26.

**tests/*.rs: 77 `#[test]`.** Per file: accord 3, assignment 6, cli 8, decision_update 8, epic_completion 10, init 4, kind 7, link 5, reference 3, review 3, sync 20.

## 3. Classification of tests/
All 11 are real-binary e2e. Each uses `Command::new(env!("CARGO_BIN_EXE_tandem"))` (`accord_behavior.rs:5`, `assignment_behavior.rs:5`, `cli_behavior.rs:4`, `decision_update_behavior.rs:12`, `epic_completion_behavior.rs:15`, `init_behavior.rs:9`, `kind_behavior.rs:10`, `link_behavior.rs:8`, `reference_behavior.rs:8`, `review_behavior.rs:16`, `sync_behavior.rs:43`). None imports crate internals. No mocks or fakes turned up in a grep for `fake|mock|stub|PATH|HOME`.
- State is isolated. Each test builds a unique `std::env::temp_dir()` directory (for example `accord_behavior.rs:38`, `sync_behavior.rs:15`, `epic_completion_behavior.rs:19`) and runs `tandem init` there.
- Cleanup is a `remove_dir_all` at the end of each test, so a failing test leaves its directory behind.
- `review_behavior.rs` and `epic_completion_behavior.rs` use real `git init` repos with a one-line README baseline. They are real repos, not mock fixtures.
- `sync_behavior.rs` uses real Git remotes, clones and worktrees, with `TANDEM_SYNC_TIMEOUT=5`. One command also sets `GIT_CONFIG_GLOBAL=/dev/null` (:247-253).
- Only `cli_behavior.rs` help/landing tests run with no workspace argument. They run in cargo's package cwd, and they only print help.
- No file clearly violates the real-system, isolated-temp-state, no-mocks policy. Those that name "fixture" in prose are temp repos.
- The TUI has no e2e at all. The only TUI reference in tests/ is `tui --help` (`cli_behavior.rs:67`).

## 4. Coverage if all unit tests were removed
**What still runs:**
- The 77 e2e tests (via `cargo test`, which `release` still runs).
- fmt, clippy `-D warnings`, and the release and dist builds.
- The site build, link check and audit.
- The `release_checks.sh` notes, version, manifest and published-asset checks.
- The `dev-check` smoke, which is not part of `release`.

**What is already covered by e2e:**
- Accord claim, deliver, rework, release and block through the CLI: accord, assignment, epic_completion and cli tests.
- Review criterion mismatch: `review_behavior.rs`.
- Sync conflict and merge behaviour: `sync_behavior.rs` covers compatible edits combine (:410), contradictory edits stop (:441), complete-vs-edit asks (:474), held and invalid records (:529-938) and resolve keep-remote (:770).
- Migrate: three sync tests, `sync_behavior.rs:938`, `:1081` and `:1229`.
- Papercut, epic and subtask placement: `kind_behavior.rs` and `epic_completion_behavior.rs`.
- Links, decisions and references.

**Behaviours covered only by unit tests (inference from names, because e2e names show no equivalent):**
- **TUI, the largest gap.** 205 tests: `tui/mod.rs` 136, theme 26, rules 14, logs 13 and the rest. No e2e, smoke or release step touches TUI behaviour. This includes the tests in `tui/mod.rs` that call `read_board_document`.
- **Accord transition matrix.** `protocol/accord.rs` has `protocol_0_3_transition_matrix_is_explicit`, `state_effects_cover_all_accord_actions_and_rework` and `delivery_requires_meaningful_evidence`. In `app/accord.rs`, `accord_transition_preserves_metadata_syncs_state_and_appends_events` and `accord_definition_fields_survive_every_transition` cover per-transition behaviour and metadata. `tests/accord_behavior.rs` has only 3 tests (invalid disposition, counts, empty evidence).
- **Hierarchy and role validation.** `decision_seven_roles_and_id_forms_are_strict` and `papercut_may_be_root_or_epic_child_but_never_a_subtask` in `protocol/hierarchy.rs`, plus the `app/tasks.rs` completion-rejection tests. e2e covers only part of this, through `kind_behavior`, `epic_completion` and the clear-parent tests in `cli_behavior`.
- **Merge and ID internals.** `protocol/merge.rs` (5: set, typed-link, text-merge, and ledger-extension rules), `protocol/ids.rs` (7: canonical, provisional and numbering rules) and `project/sync.rs` unit tests (archive vs edit conflict, provisional-ID rewrite). e2e exercises these end to end but not their edge cases.
- **Migrate internals.** `project/migrate.rs` (5): ambiguous-task byte identity, uid and config identity insertion, and decisions and rules never rewritten. e2e covers `sync_behavior.rs` migrate only at the scenario level.
- **Concurrency and corruption.** `project/events.rs` has `concurrent_first_use_converges_on_one_persisted_actor` and `concurrent_appends_produce_complete_unique_sequences`. `project/mod.rs` has corrupt-actor-event and strict-vs-tolerant read tests. `project/write.rs` has stale-snapshot rejection.
- **Others.** `app/links.rs` (9), `protocol/diagnostic.rs` (8, epic-warning rules; epic e2e covers most), `cli/parse.rs` (4) and `rules` composite-ID provenance.
- **Review/answer guard.** `app/review_contract_tests.rs` (1) persists validation evidence without a review status. `review_behavior.rs` has 3 e2e tests, so I found nothing there that is lost by default. I did not find an e2e test for the ask-reviewer guard visible in the recent commits (`0770499`, `4e3f8a5`). Verify before cutover.

## 5. Guidance that conflicts with removal
- `AGENTS.md:174-175`: "Use `just dev-check` for native tests and a Git-backed workflow smoke test."
- `AGENTS.md:214`: "Add tests with protocol changes; do not add schemas or fixtures in v0."
- `justfile:52`: "Run native/CLI tests and a Git-backed assignment and board smoke test." The same wording is in the `dev.sh` check messages: "Running the full native/CLI test suite..." (dev.sh:101).
- `tandem rules list` has no rule that mentions unit tests. always-4 (verify yourself with `hc read`) is the nearest.
- Board support for the cutover:
  - `task-93` (`.tandem/tasks/task-93.md:17`) records a "new global testing rule: no unit tests… E2E-only".
  - `task-131` is the research task for this cutover. It names TD-02 and TD-04 and says "No removals in this task".
- README, docs, protocol and site/src reference no unit tests. A grep for "unit test", "cargo test" and "#[test]" found nothing there.

## 6. Dead-code allows (TD-04)
Attributes found: `main.rs:1` (`#![allow(dead_code)]`), `app/error.rs:2`, `cli/parse.rs:2`, and `app/queries.rs:141`, `:149`, `:161`. There is also `app/mod.rs:8`, an `allow(unused_imports)` on `pub(crate) use error::{Error, ErrorKind}`. I did not test that one.

In a /tmp copy I removed the four `allow(dead_code)` attributes that live in `main.rs`, `error.rs`, `parse.rs` and `queries.rs`. A non-test `cargo build` then gave 35 warnings, all from the `main.rs` crate-wide allow, plus `Conflict` and `with_details`/`code` in `error.rs`.
- **Stale allows.** `cli/parse.rs:2` and the three in `queries.rs` produced no warnings. They can be removed alone. `Scope`, `find_rule` and `documents_for_scope` are used in non-test code.
- **Dead in the non-test build** (35 warnings), across `app/tasks.rs` (13), `app/decisions.rs` (4), `app/queries.rs` (`load` and 3 snapshot methods), `app/review.rs`, `app/support.rs`, `project/sync.rs`, `project/write.rs`, `protocol/accord.rs:78` (`ACTIONS`), `tui/board/mod.rs` (`ALL`, `plural_suffix`), `tui/theme.rs:519` and `tui/validation.rs:123`. Examples:
  - `withdraw`;
  - `MoveOptions`, `CancelOptions`, `WithdrawOutcome` and `MoveTaskOutcome`;
  - `date_from_timestamp`;
  - `board_fingerprint`;
  - `create_new_sequential_document_*_after`.
- **Used only by unit tests.** I compared a non-test build against `cargo test --no-run --bin tandem`. These stop warning once tests are included:
  - `app/accord.rs:412`: `previous_status` and `synced_state`.
  - `app/decisions.rs:41` and `:63`: `path`.
  - `app/tasks.rs:105` and `:151`: `path`.
  - `app/tasks.rs:170`: `log_path` and `has_completion_warnings`. The test uses are `tasks.rs:1437` and `:1480-1485`.
  - `app/error.rs`: `code()` (used only in test lines `error.rs:90-103`) and `ErrorKind::Conflict` (constructed only in the test at `error.rs:100`).
  - `project/mod.rs:459`: `read_board_document`, used only in `tui/mod.rs` tests (:3822-4033).
- **Dead in both builds, so removable irrespective of the cutover.** `with_details`, `load`, `withdraw`, the 3 snapshot methods, `ACTIONS` and the others in the list above.
- This was an inference from compiler output, not a code-by-code audit. Re-run it after any cutover.

## 7. Proposed cutover as ordered, revertible commits
1. **Inventory and gap tests.** Before it: run `cargo test --release` and `just dev-check` clean on main, and keep the baseline counts (320 unit, 77 e2e). Add real-binary e2e tests in the `tests/` style only where a critical path has no e2e:
   - non-claim accord transitions: block, resume, fail, rework and release;
   - the ask-reviewer completion refusal from commits `0770499` and `4e3f8a5`;
   - hierarchy role rejections (decision roles, subtask depth) if `kind_behavior` and `cli_behavior` do not cover them;
   - rules composite IDs.
   Also decide how TUI coverage is handled. The options are an `hc` terminal smoke added to `dev.sh` or an explicit acceptance that the TUI becomes unguarded. Check that each new test is isolated, uses the real binary and fails when the guarded code is broken.
2. **Cutover commit.** Remove the `#[cfg(test)]` modules and the two `*_tests.rs` files (and the `#[cfg(test)] mod review_contract_tests;` line in `app/mod.rs`); that is the whole cut. Before it: step 1 is merged, the owner has approved removing the TUI tests, and the task-93 hold is lifted. After it: `cargo test --release` still has all 77 e2e tests, and `cargo clippy --all-targets --all-features -- -D warnings` passes. The commit is one revert away from restoring everything.
3. **Wording commit.** Update the `justfile:52` comment, `dev.sh:101-102` and `AGENTS.md:174-175` and `:214`. They should describe "real-binary e2e tests" instead of native and unit tests, and "protocol changes need e2e coverage". Check that no site or docs page cites unit tests (none found) and that `tandem rules list` is consistent with the new wording. `scripts/tests/test_dev.sh` and `scripts/tests/test_release_checks.sh` are unaffected.
4. **TD-04 commit.** Remove the dead-code allows and the dead items:
   - Test-only items: `code()`, `Conflict`, `read_board_document`, `log_path`, `has_completion_warnings`, and the unused outcome-struct `path` and `previous_status`/`synced_state` fields.
   - Items dead even with tests: everything in the "dead in both builds" list.
   - The stale allows in `cli/parse.rs:2` and `queries.rs:141,149,161`.
   - Last, `main.rs:1` and `error.rs:2` once no warnings remain.
   Before it: re-run the dead-code probe after step 2, because items used only by the removed tests will newly warn. After it: `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --release` and the dev-check smoke all pass. The stale allows can be split into an earlier, independent commit.

## Remaining gaps
- I did not run the test suites. Which e2e tests would actually fail without each unit-test-covered rule is untested, so the step 1 list comes from test names. Confirming it means a mutation-style check or a read of the bodies, one rule at a time.
- A TUI validation plan is not defined anywhere. The board says only "no unit tests, E2E-only", and `just release` has no TUI check.
- The decision needed from the owner: should the cutover also drop the 205 TUI tests, or only the 115 non-TUI ones?