---
id: task-127
uid: 956d9640-453d-4489-922c-e3d373953290
type: task
kind: "research"
title: "Trace why Tandem's barely used fields and commands exist"
references: ["herdra:task-406", "herdra:task-406-17"]
tags: ["docs"]
accord:
  status: "claimed"
  claimedAt: "2026-12-10T16:15:00Z"
  updatedAt: "2026-12-10T16:19:44Z"
createdAt: "2026-12-10T16:14:48Z"
updatedAt: "2026-12-10T16:19:44Z"
assignee: "pi:unused-field-origins"
archivedAt: "2026-12-10T16:19:44Z"
resolution:
  outcome: "completed"
  note: "Manus Unused field origins [task-127] finished by its starter on the shared checkout /home/algorant/Projects/tandem; no merge, and no commit range is attributed to it."
---
# Why Tandem's barely used fields and commands exist (task-127)

**Answer.** All nine items were added on purpose, and all except `dueDate` trace to a task. Recorded reasons: ADR compatibility (Decision `supersedes`), papercuts that link to related work instead of nesting (`links`/`link`), kind-driven rules for research and papercut Tasks, Pi needing a complete assignment read (`assignment`), and moving each board to its own `tandem` branch (`migrate`, decision-9). No record says why `dueDate` exists: it predates the first board task and was planned inside a "broad feature parity with the live Brainfile project" CLI spec. Brainfile's public schema has `dueDate`, so it was probably carried over (Inferred). No record says why epics were wanted either, only how they should work. Everything except `dueDate` is promised in `protocol/` or the release notes. The cheapest clean-ups are `dueDate` (undocumented, untested, about 12 lines) and the dead `supersededBy` code. `migrate` is the only large item an outside user may still need. These are recommendations only; nothing is decided.

Usage counts come from the audit (TD-07): 1,765 records on the Herdra, `.pi` and Tandem boards. "No caller" means nothing in Pi's extensions, skills or scripts, or in Herdra's `bin/` and `pi/`, calls or tells anyone to use it.

| Item | Introduced | First release | Requesting task | Why (recorded) | Used today | Promised publicly | Recommendation |
|---|---|---|---|---|---|---|---|
| field `dueDate` | `c2a3b98`, 2026-06-26 (planned in `1f55798` the same day) | tandem-tui-v0.1.0 / tandem-v0.2.0, 2026-06-28; `update --due-date` in v0.3.0 (`2155cce`) | none. It predates the first board task (2026-06-27) | **Unknown.** It is one of the `add` flags in the Brainfile-parity CLI plan. Brainfile has `dueDate` (Inferred origin) | 2 records | **No.** Only `--due-date` in `--help` (no description) and a TUI "Due" line | **Deprecate**: the flag warns for one release, then is removed. Existing frontmatter is preserved as an unknown field, so no board breaks. Or **document** it if Algorant wants due dates |
| field `supersedes` (Decision) | `5f9adcb`, 2026-07-01 | v0.4.0, 2026-07-01 | old task-85 under old task-81 | ADR compatibility: "ADR-typical metadata such as … supersedes/superseded-by" (task-81, agreed direction) | 1 record | **Yes**: `protocol/README.md:48,50,117`; v0.4.0 release notes | **Keep.** Decisions are few, so rare use is expected. Separately remove the dead `supersededBy` code (its flag went in v0.12.0) and document how the field differs from the `supersedes` link type |
| field `links` | `24e4184`, 2026-10-01 | v0.16.0, 2026-10-01 (protocol 0.5.0) | task-56 (direction from task-22) | "Pi wants papercuts to stay standalone while connecting to the work they relate to… closed as `fixed-by` that Task… instead of with a manual note" | 8 records | **Yes**: `protocol/links.md`, `protocol/README.md:54,117`, `RELEASES.md:194` | **Keep and document.** It is part of protocol 0.5.0, so removing it means a protocol bump and a migration for outside boards. `docs/` has one table row for it |
| kind `epic` | `6548943`, 2026-07-01 (plus docs `8794b0c`, TUI `8fbdc87`) | v0.4.0, 2026-07-01 | old task-80, old task-82 (docs: old task-84) | **Why epics were wanted is unknown.** Recorded: "minimal epic support without… a new first-class document type or heavy project-management system". decision-5 (2026-08-31) later made `kind: epic` the marker for the Epic hierarchy role | 10 records | **Yes**: `protocol/README.md:37,42,85`; `docs/concepts/index.md:10` | **Keep.** It is the Epic role itself (`hierarchy.rs:193`), not an extra flag. Removing it would change the protocol's hierarchy |
| kind `papercut` | `d60f525`, 2026-10-01 (TUI `e785283`; sections `c519eba` v0.16.2) | v0.16.0, 2026-10-01 | task-55 (answers task-22) | "Research and papercut both need semantics beyond tags": kind drives required fields, default priority, placement and Pi routing. A document type before 0.3.0, then a tag | 339 records | **Yes**: `protocol/README.md:21,37,139`; `RELEASES.md:181-200` | **Keep.** It is heavily used |
| kind `research` | `d60f525`, 2026-10-01 | v0.16.0 | task-55 (task-22) | Same as papercut. It was a tag before | 149 records | **Yes**: same as papercut | **Keep** |
| command `assignment` | `a7a60dc`, 2026-09-05 | v0.12.4, 2026-09-05 | task-13 (proposal from Pi task-59) | `show` returned only child summaries. Pi needed one coherent read of a Task and its milestones, with a scope token that does not change on ordinary progress: "the smallest justified native extension" (`plan/task-13-pi-handoff.md`, deleted in `a356a45`) | No caller in this stack. Only the CLI calls `app::assignment` | **Yes**: `protocol/assignment.md` (113 lines), `protocol/README.md:137-139`, `docs/cli/index.md:13`, `RELEASES.md:350-354` | **Document** it (its `--help` is blank), or **deprecate** it with one release of warning if Algorant wants to drop the Pi-era contract. Outside scripts that parse `assignment --json` would break |
| command `link` | `24e4184`, 2026-10-01 | v0.16.0 | task-56 | Same as `links`. v0.16.2 tells users to run `link add … relates-to` instead of nesting research and papercut Tasks | No caller in this stack (the `links` field is set 8 times) | **Yes**: `docs/cli/index.md:22`, `RELEASES.md:158,194`, `protocol/README.md:139` | **Keep**, together with `links`. Removing only the command would remove about 30 lines and leave the field with no way to edit it |
| command `migrate` | `ce6281e`, 2026-09-30; 0.4.0→0.5.0 step in `d60f525`, 2026-10-01 | v0.15.0 (tagged 2026-10-01); 0.5.0 step in v0.16.0 | task-49-7 under task-49 and decision-9; task-55 for the 0.5.0 step | decision-9 ("Accepted by Algorant on 2026-09-30"): move board sync onto a `tandem` branch, because IDs collided and pulls blocked across machines. `migrate` converts 0.3.0 boards once and `--adopt` brings over another machine's unpushed work. This reversed v0.12.0's "no `upgrade`/`migrate` command" | No local use: all 23 boards here are on 0.5.0 | **Yes, and users are told to run it**: `RELEASES.md:181,185,204,212`, `protocol/README.md:125-133,141`, `docs/cli/index.md:24`. The 0.3.0 and 0.4.0 refusal messages name it | **Keep for now; document a support window.** It was last required by v0.16.0. Removing it later (about 1,500 lines) means changing the refusal messages to "migrate with tandem ≤ <last version>". Outside users still on 0.3.0 or 0.4.0 boards are unknown |

## Evidence

Each commit and its first tag were checked with `git log` and `git tag --contains`, filtered to `tandem-v*` because `preserved/*` tags also match. Tag dates are the tag commit dates.

| Commit | Date | Subject | First tag (date) |
|---|---|---|---|
| `3d1c4f2` | 2026-06-26 | Initial Tandem specs (TUI spec lists "due date badges", `tandem-tui/spec.md:68`) | tandem-tui-v0.1.0 (06-28) |
| `1f55798` | 2026-06-26 | Add Tandem CLI v0 command reference (`--due-date` at `tandem-tui/plan/spec.md:171,178`) | tandem-tui-v0.1.0 |
| `c2a3b98` | 2026-06-26 | Expand Tandem CLI command coverage (implements `--due-date`) | tandem-tui-v0.1.0, tandem-v0.2.0 (06-28) |
| `2155cce` | 2026-06-30 | `update` command with dueDate among its fields (old task-74) | tandem-v0.3.0 |
| `5f9adcb` | 2026-07-01 | task-85: strengthen ADR-compatible decisions (8 files, +495) | tandem-v0.4.0 (07-01) |
| `6548943` | 2026-07-01 | task-82: add epic kind CLI support (cherry-pick of `04c5c44`, which is not in this clone; +153/−31) | tandem-v0.4.0 |
| `a7a60dc` | 2026-09-05 | Squash worker-task-13 (assignment; 14 files, +1590) | tandem-v0.12.4 (09-05) |
| `2a2cbcf` | 2026-08-30 | protocol 0.3.0 cutover; removes `--superseded-by` and other Decision prose flags | tandem-v0.12.0 (08-31) |
| `ce6281e` | 2026-09-30 | sync through the `tandem` branch; adds `migrate` and `--adopt` | tandem-v0.15.0 (10-01) |
| `d60f525` | 2026-10-01 | research and papercut kinds, protocol 0.5.0 (29 files, +1462/−158) | tandem-v0.16.0 (10-01) |
| `24e4184` | 2026-10-01 | typed links (16 files, +1610/−8) | tandem-v0.16.0 |

### dueDate
- **Reason.** Observed: the plan spec (`1f55798`) says at line 19 "The CLI/TUI baseline is broad feature parity with the live Brainfile project". `--due-date` is in its `add` flag list. Brainfile's public site today lists `dueDate` among its task fields and `--due-date` among its `add` flags (brainfile.md). No Tandem record asks for it, and the earliest old-board task (2026-06-27T03:42Z) is later than `c2a3b98`. old task-74 lists `dueDate` only as "workflow-orthogonal metadata".
- **Cost.** About 12 source lines in 5 files: `app/tasks.rs:95,129,324,568,605,706`, `app/dto.rs:136,295`, `cli/model.rs:122,237`, `cli/commands.rs:215,510,596`, and the TUI "Due" line at `tui/board/mod.rs:2683`. No tests. Help: `--due-date <DUE_DATE>` with no description in `add task --help` and `update --help`.
- **Public.** None in `protocol/`, `docs/`, `site/`, `README.md` or `RELEASES.md`.

### supersedes (Decision field) and the link type of the same name
- **Reason.** Observed: old task-81 (`7cd9c97:.tandem/logs/task-81.md`) says "compatible with common ADR expectations… supersedes/superseded-by". old task-85 delivered it. v0.4.0 notes (`tandem/GITHUB_RELEASE_NOTES.md` at the tag; `RELEASES.md` starts at 0.6.0): "Clarified Decision metadata such as … `supersedes`, and `supersededBy`".
- **Drift.** `--superseded-by` was removed in `2a2cbcf` (v0.12.0), but the 0.12.0 note does not name it. The dead code that reads and stores `supersededBy` remains at `app/decisions.rs:32,121,501,531,540,554-555`, `app/dto.rs:225,328` and `tui/decisions.rs:803-805`. `protocol/README.md:48` now says there is no manual `supersededBy`.
- **Cost.** About 25 lines: `app/decisions.rs`, `dto.rs`, `cli/model.rs:146,260`, `cli/commands.rs:252,542,578`, `protocol/merge.rs:18`, `tui/decisions.rs:794-805`. Tests in `tests/decision_update_behavior.rs:124-177,353-402,496-512` and a unit test at `app/decisions.rs:648`.
- **Link type.** The `supersedes` link type is a separate feature (`24e4184`). `protocol/links.md:19` says the two are unrelated. On the Tandem board no record uses the `supersedes` link type.

### links field and link command
- **Reason.** Observed, task-56 Why: "`references` is untyped today. Pi (~/.pi) wants papercuts to stay standalone while connecting to the work they relate to…". task-22 (direction agreed with Algorant): papercuts connect "through links, not nesting". v0.16.2 warns on nested research and papercut Tasks and suggests `link add … relates-to` (`app/tasks.rs:192-200`).
- **Cost.**
  - Link-only files: `protocol/links.rs` 357 (about 120 of it tests), `app/links.rs` 672 (about 365 tests), `tests/link_behavior.rs` 288, `protocol/links.md` 62.
  - Scattered across the CLI, frontmatter, merge, tasks, DTOs and queries: about 210 lines.
  - Total about 1,600 lines, about 790 of them tests.
  - The command handler alone is `cli/commands.rs:837-868` (32 lines). `complete --fixed-by` (`app/tasks.rs:985`), `show` and `list --link/--linked-to` also use links.
- **Public.** `protocol/links.md`, `protocol/README.md:21,54,117,139`, `docs/cli/index.md:22`, `RELEASES.md:158,185,194`. Protocol versions before 0.5.0 reject `links`.

### Kinds: epic, research, papercut
- **Epic reason.** Observed, old task-80 at `7cd9c97`: "Add minimal epic support without introducing a new first-class document type or heavy project-management system". The only example is "a docs-launch epic". Why epics were wanted is not recorded. Epic was the first highlight of v0.4.0, alongside ADR Decision metadata, TUI badges, a grouped Epic arrangement and the per-actor event log.
  - Decision-5 (current board, 2026-08-31) made `kind: epic` the Epic hierarchy role marker: root-only, with a global `task-N` ID (`protocol/hierarchy.rs:193-195`).
  - The old board's decision-5 is a different, unrelated record (release-note curation).
- **Research and papercut reason.** Observed, task-22 Findings: "Kind drives the required fields at `add`, the default priority, the papercut placement rule, and (in Pi) the Worker/Subagent route and batch runs." New types and standing container Epics were rejected because "they need exceptions to closure, identity, and reparenting rules". task-55: "Direction agreed with Algorant on 2026-10-01"; tags go back to being topical only.
  - Papercut history: a document type in 0.10.0, a tag from 0.3.0 (`RELEASES.md:426`), a kind from v0.16.0.
  - v0.20.0 dropped the acceptance requirement for every kind (`RELEASES.md:16`), so papercut's "title only" advantage at `add` no longer distinguishes it.
- **Cost.**
  - Research and papercut: about 700 non-test lines, of which about 250 are migration and sync code. That covers placement and priority in `hierarchy.rs` and `app/tasks.rs`, `--kind` filters, `migrate.rs` `convert_kinds` (210-351), and TUI kind sections and chips (about 400-500 TUI lines).
  - Tests for research and papercut: about 1,100-1,300 lines, including `tests/kind_behavior.rs` (421 lines, shared by all three kinds).
  - Epic-only code is under 100 lines (Inferred). The rest is shared role code plus `tests/epic_completion_behavior.rs` (492 lines).
  - These TUI and test figures are grep-based estimates.
- **Public.** `protocol/README.md:35-46,85,129-131`; `protocol/assignment.md:54,66`; `RELEASES.md:179-200,307-316`; `docs/concepts/index.md:8,10`. `docs/` does not mention research or papercut.

### assignment
- **Reason.** task-13: "Implementation proposal from Pi task-59… simple, fast coordination, native CLI/TUI authority, Task=assignment/Subtask=milestone, and no attempt-history system". It also says "Do not add a new API merely to duplicate existing show operations; prove the gap first." The handoff file (`a356a45^:plan/task-13-pi-handoff.md`) proves the gap: `show` returned child summaries only, with no coherent snapshot.
- **Cost.** `app/assignment.rs` 318, `protocol/assignment.rs` 259, `protocol/assignment.md` 113, `tests/assignment_behavior.rs` 605, handler `cli/commands.rs:277-306`. About 1,325 lines. The only caller is the CLI: the TUI, sync and project code do not call it. `tandem assignment --help` has no description.
- **Released with it.** v0.12.4 also shipped the TUI Actions menu, Git checkpoints (removed in v0.15.0) and rejection of blank delivery evidence.

### migrate
- **Reason.** decision-9 (accepted by Algorant 2026-09-30) and the design doc `a356a45^:protocol/plan/independent-metadata-sync.md` §11 and §14.
  - It adds uids and a `workspaceId`, publishes the `tandem` branch, and untracks `.tandem/` in one source commit.
  - `--adopt` is the only surviving form of collision renumbering ("Automatic refile/renumber… retained only as migration adoption").
  - It was rehearsed on clones of this repo, `~/.dotfiles` and `~/.pi` (task-49-7 evidence).
  - Using `migrate` for the 0.4.0→0.5.0 step is not explained in task-55. Inferred: it reused the existing version-stepping command.
- **Cost.** `project/migrate.rs` 831 (about 140 tests), handler `cli/commands.rs:1097-1236` (140), migration-only helpers in `sync.rs:1296-1552` (about 250), migrate tests in `tests/sync_behavior.rs:929-1234` (about 306). About 1,500 lines removable.
- **What removal would keep.** The old-board refusal (`app/project.rs:233-262`) stays, but its messages at `:246,248,257`, `sync.rs:627,1600` and `cli/landing.rs:30` name `tandem migrate` and would need new wording.
- **History.** task-65 (canceled 2026-10-06): a single unsynced record blocked `migrate` on cart-lab's `~/.pi` board. Resolution: "Pre-0.5 boards are unsupported; every live board is on 0.17."

## What a change would mean for outside users
- Unknown fields are preserved, so removing a flag (`dueDate`, `assignment`) does not break existing boards. It breaks scripts that pass the flag or parse the command's JSON. A one-release deprecation warning plus a RELEASES.md note is the usual path.
- Removing a protocol field or kind (`links`, `epic`, `research`, `papercut`, Decision `supersedes`) changes protocol 0.5.0. That needs a version bump and a migration step for outside boards, which is the cost `migrate` exists to carry.
- Removing `migrate` strands any outside 0.3.0 or 0.4.0 board unless the refusal message points to the last release that can migrate.

## Gaps
- Algorant's own words are not recorded for any item. The Sideshow session `urf4z8sWgj8` and the `~/.pi` conversations behind task-22, task-55 and task-56 were not read.
- Only Algorant can say why `dueDate` was added or why epics were wanted.
- Cherry-pick sources `04c5c44`, `1fa480a` and `089fc10` are not in this clone.
- Whether any outside user calls `assignment`, `link` or `migrate`, or holds a pre-0.5.0 board, is unknown.
- TUI and test line attributions for the kinds are grep-based estimates.