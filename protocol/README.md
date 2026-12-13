# Tandem Protocol 0.5.0

This directory is the normative specification for Tandem's local-first coordination format. The executable implementation is `tandem/src/protocol/`; filesystem discovery and persistence belong to `tandem/src/project/`.

## Workspace layout

A 0.5.0 workspace contains:

```text
.tandem/
  tandem.md
  tasks/       # active Task and Epic Markdown records
  decisions/   # durable Decision Markdown records
  rules/       # one Rule per Markdown file
  logs/        # archived Task records
  events/      # one JSONL ledger per actor
```

In a Git repository the board is the `.tandem/` folder of the main worktree, ignored by the source branch and synchronized through the repository's `tandem` branch (see [Sync](#sync)). Every linked worktree uses the main worktree's board. A board outside Git is a plain local folder.

The workspace frontmatter must contain `protocolVersion: 0.5.0`, a permanent `workspaceId` (random UUID), `title`, and the active `states` (`todo`, `in-progress`, `validation`). A migrated board also records `migratedFrom`, the source commit whose 0.3.0 board it came from. Another protocol version fails clearly with both detected and required versions; a 0.3.0 or 0.4.0 board is converted once with `tandem migrate` (see [Migration](#migration)). **Every machine that shares a board must install the new Tandem before that board is migrated to 0.5.0 and synced:** older versions reject the new protocol version, the `research` and `papercut` kinds, and typed `links`.

Actor identity is checkout-local: `<git-dir>/tandem-actor-id` for the current checkout (a linked worktree has its own Git directory), or `.tandem/actor-id` for a board outside Git. It is never inside the synced board and never committed.

## Documents

Only `task` and `decision` are first-class documents. Unknown fields and Markdown bodies are preserved.

Every Task, Subtask, Epic, Decision, and Rule has a permanent `uid` (random UUID) written at creation. The `uid` identifies the record across machines and never changes. The human `id` is sequential. A record created on a board that syncs through a remote first receives a provisional ID `<prefix>-new-<first 8 hex of uid>` (for example `task-new-3f9a2c1d`, `decision-new-…`, `always-new-…`); publication assigns the next sequential ID against the shared board, renames the file, and rewrites every whole-token occurrence in records and event ledgers. The shared `tandem` branch never contains a provisional ID, and a published ID never changes. A lookup by an outdated provisional ID resolves through the uid prefix; an ambiguous prefix is an error. A board without a remote allocates sequential IDs directly.

Tasks use immutable global `task-N` IDs for root Tasks, Epics, and direct Epic children. A normal Task directly beneath a normal Task is a leaf Subtask with immutable `task-N-M` ID. A provisional `task-new-<hex>` ID is valid in every role until publication. Epics (`kind: epic`) are root-only. Subtasks cannot have children, and reparenting may not change role or invalidate the ID. `parentId` is task-only and resolves only Epic → Task or Task → Subtask relationships. Decisions are linked with `references`, never hierarchy.

Active Tasks have `state` and a mandatory `accord`. State is exactly `todo`, `in-progress`, or `validation`.

### Task kinds

`kind` is optional and is exactly one of `epic`, `research`, or `papercut`; any other value is invalid. A Task without `kind` is a standard Task. Tags are topical only: Tandem never reads a tag as a kind, and there is no tag fallback. Classification comes from `kind` alone, and there are no standing container records.

| Kind | Required at `add` | Default | Placement |
| --- | --- | --- | --- |
| none (standard) | title | none | root, Epic child, or Subtask |
| `epic` | title | none | root only |
| `research` | title | none | anywhere, including as a Subtask |
| `papercut` | title | `priority: low`, overridable | root Task or direct child of an Epic; **never a Subtask** |

Acceptance criteria are optional for every Task kind at creation and update; `update --clear acceptance` is valid for any Task. A papercut is placed at the top level or directly under an Epic. Creating one beneath a Task, reparenting one into a Task, or changing the kind of an existing Subtask to `papercut` is a structural validation error, and a board containing such a record is invalid. Archived Logs keep any legacy `research`/`papercut` tags unchanged; nothing reads them as kinds.

Decision metadata includes `status` (`proposed`, `accepted`, `rejected`, `deprecated`, `superseded`), automatic `createdAt`/`updatedAt`, automatic `decidedAt` on acceptance or rejection, `deciders`, `supersedes`, `references`, and `tags`. ADR prose belongs in the Markdown body. There are no manual `date`, `supersededBy`, or prose metadata flags.

`decidedAt` records the latest actual transition into `accepted` or `rejected`, including creation directly in either status. It is retained when the decision later moves to `proposed`, `deprecated`, or `superseded`; repeating an unchanged status is a no-op and never backfills a historical record. Common `update` resolves the document's actual type and edits Decision metadata (`title`, `body`, `status`, `deciders`, `supersedes`, `references`, `relatedFiles`, `tags`) without rewriting unrelated fields or the Markdown body.

`references` accepts document IDs and absolute `http(s)` URLs. Document IDs resolve against the workspace, and an unresolved ID is a warning; absolute URLs are opaque loose links that Tandem never fetches, never rewrites, and never warns about. Repository paths are path metadata for `relatedFiles`, which is not validated. Reference warnings cover active Board records (Tasks and Decisions); archived Logs are immutable history and never emit missing-target warnings.

Typed relationships between records (`relates-to`, `duplicates`, `fixed-by`/`fixes`, `supersedes`) use the separate optional Task field `links`, specified in [`links.md`](links.md). `references` stays the untyped loose list and is neither replaced nor converted.

Rules use composite IDs such as `always-12`, a category (`always`, `never`, `prefer`, or `context`), optional `source`, timestamps, and rule text as the Markdown body. Reclassification is delete-and-add.

`enabled` is an optional YAML boolean: omission means `true`, without rewriting or migrating the record. Other types are errors. New rules explicitly store `enabled: true`. Disabled rules remain discoverable with the same UID, ID, category, source, creation timestamp, text and unknown metadata. Ordinary edits preserve their enabled state and unrelated metadata.

Enabling or disabling a rule already in that effective state is a no-op: no write, timestamp change or event, including enabling an older rule with no `enabled` field. A real transition patches only `enabled` and `updatedAt` and emits the existing `rules.updated` event with action `enable` or `disable` and `ruleId`. Disabling requires no warning or confirmation; rules are guidance, not an access-control boundary.

`rules list [CATEGORY]` selects enabled rules by default; `--all` includes disabled rules. JSON list data remains an array, with `enabled` on each item. `rules enable ID` and `rules disable ID` return the final published `id`, `enabled`, `changed` and the normal `sync` result. TUI management retains all rules, with literal On/Off state and counts. Selection is separate from applying guidance: agents re-read enabled rules at session start, check success and warnings, then apply them. Neither a toggle nor a read pushes context into running agents. Failed reads must be reported and resolved, never silently replaced with empty or old guidance. Reads read the board files as they are and never fetch, so a rule list is current as of the last sync, not a guarantee of freshly fetched remote state.

Fresh initialization creates these six enabled rules through normal rule allocation and events:

- always: Read current project rules before starting work.
- always: Use Tandem CLI/tools for coordination changes.
- never: Do not edit board files directly.
- never: Do not alter archived records.
- prefer: Keep work small and independently verifiable.
- context: The Board holds active work; Logs hold completed history.

Initialization reports their final published identities and per-file instruction-pointer outcomes. Only existing `AGENTS.md` and `CLAUDE.md` at the resolved project root receive this exact whole line, once: Read the current project rules with `tandem rules list` before starting work. Existing matching lines are not duplicated; missing files or missing symlink targets are skipped, not created. Symlinks to regular files are supported by appending in place to the resolved target; aliases of the same file receive one insertion. Preserve existing bytes, newline convention, mode and symlinks. Directories/non-regular targets are errors. Preflight before board creation, detect target changes/disappearance, and report a late failure as partial initialization rather than pretending success or rolling back user state. This does not make init rerunnable.

This additive field keeps protocol **0.5.0**. **Upgrade every sharing client to Tandem 0.17.3 and restart older clients before relying on disabled rules:** older readers ignore the state and older writers may discard it. No board migration is needed.

## Accord and archive

Accord statuses are `ready`, `claimed`, `delivered`, `rework`, `blocked`, and terminal `accepted` or `failed` in Logs. Acceptance criteria are optional and do not gate `ready`, delivery, or completion. `add task TITLE --claim NAME` creates the Task as `in-progress` with a claimed Accord and top-level `assignee` in one write, recording the `accord.claimed` event; `claim` sets top-level `assignee`; `release` clears it and returns to `ready`; `deliver` requires a summary and at least one evidence entry containing non-whitespace text; `resume` changes blocked to claimed. `complete` atomically accepts delivered work and archives it. `fail` atomically archives failed work. `cancel` archives canceled work. Archived records retain the full Task and Accord plus required `archivedAt` and `resolution.outcome`. `resolution.note` and `resolution.reviewer` are optional; delivery evidence is not duplicated.

External dependencies. `blockers` are workspace-local: each entry must be the ID of a document that resolves in the same workspace, on the Board or in Logs. They accept no free text, URL, or ID from another workspace, and Tandem does not look into other boards. A dependency outside the workspace is recorded in the Task body, optionally with an absolute `http(s)` URL in `references`, and expressed with an explicit Accord `block` and `resume`. Tandem never fetches or monitors an external condition and never resumes automatically; the owner resumes manually once it is met.

A blocked Accord is separate from `blockers` and workflow `state`. Only `blockers` drive the derived `ready` and `dependencyReadiness` in the assignment projection; `references` are loose context, never prerequisites. `block` changes only `accord.status` and its `note`: it leaves `state`, `blockers`, and assignment readiness unchanged and does not make completion ineligible (`complete` still succeeds, with the usual warning when the Accord is not delivered). A consumer must therefore read the Accord status and recorded condition, not assignment readiness alone, before treating work as startable. `block` is valid from a `ready` Accord as well as a claimed one, so claiming is not a protocol precondition, but the recommended sequence is claim, block, resume, which keeps the assignee recorded while the work waits. `resume` returns the Accord to `claimed` and clears the block note, so the durable explanation belongs in the Task body.

A Task tagged `ask` closes only by a human's answer: `complete` and `cancel` refuse it unless a nonblank `--reviewer` is given (stored as `resolution.reviewer`), before any write; deliver it instead with `accord deliver`. `answer` records its own reviewer, the TUI records Algorant as reviewer when he completes an ask there, and untagged Tasks and Subtasks are unaffected. Completing a Task warns when its own Accord is neither delivered nor accepted. `complete <id> --summary <text> --evidence <text>... [--file-changed <path>...]` on a Task or Subtask whose Accord is `claimed` or `rework` records those delivery fields, accepts the Accord and archives the Task in the one locked write: it requires the summary and at least one non-empty evidence entry together, rejects any partial set of those flags or another Accord status (including an Epic) before any write, appends only `task.completed`, and emits no missing-delivery warning. Without those flags `complete` is unchanged. One narrow exception exists: a grouping Epic (`kind: epic`) whose resolved child hierarchy is nonempty and whose every descendant Task or Subtask is archived with an explicit canonical `resolution.outcome: completed` is eligible to close without that warning. Eligibility only suppresses the missing-delivery warning: for an otherwise-undelivered eligible Epic, completion adds no synthetic Accord delivery or acceptance and copies no child evidence, while normal archive and sync behavior still runs and an explicitly delivered parent still becomes accepted under the ordinary rule. Every other completion check is unchanged: active Board descendants still block closure, unresolved blockers and structural validation still fail, and an empty Epic and any absent, legacy-only, unknown, canceled, or failed descendant outcome retain the ordinary warning.

Archive outcome and delivery status are distinct. `resolution.outcome` records how an archived record ended (`completed`, `canceled`, or `failed`) and is not an Accord status; a missing or legacy-only `completion.outcome` record is not positive evidence of completion and does not qualify for child-based closure.

Validation is exceptional human escalation: `review <id> --note TEXT` enters `state: validation` and may include a reviewer; optional `--criterion TEXT` must exactly match one of the Task's acceptance criteria when supplied. Without it, no `validation.criterion` is written. `review` also creates a fresh opaque `validation.questionId` for each Review; `--kind look` stores `validation.questionKind: look`, while omission leaves it absent. List and show expose nullable flat `questionId` and `questionKind` only while the Task is on the Board in `validation`.

`answer <id> --question QID --action reply|decline|accept --note TEXT --json` answers only the current root Task Review. Under the board lock, Tandem reloads the record and rejects a missing, stale, or already-consumed question with JSON `error.code: stale` and no Task or event-ledger changes. Notes are required and nonblank. `reply` (including feedback/approval or a No requesting revisions) returns the Task to Working and records feedback; `decline` archives it canceled/not applied under normal cancellation eligibility; `accept` is valid only for a Look and uses normal completion eligibility, including active-descendant and blocker checks and the ordinary warning for undelivered work. An answer stores `lastAnswer: {questionId, action, note, assignee}` on the record, where assignee is an informational snapshot at answer time. List, show, and answer's success row expose this receipt, including from Logs and after a replacement Review. Existing `accord rework` and completion behavior remain unchanged; Review status is not stored.

`accord release <id> --note <text>` returns work to `ready`, resets workflow `state` to `todo`, and clears its assignee so the Task is claimable again. It accepts an optional `--disposition reassign|discarded`, defaulting to `reassign`; disposition is event data on `accord.released`, not an Accord status. Read projections derive `attemptCount` from `accord.claimed` events, `reworkCount` from `accord.rework` events, and `discardedCount` from released events whose disposition is `discarded`. Counts cover every attempt for the Task, including archived Tasks, and are not editable document fields. Adapters should record post-delivery corrections with `accord rework` rather than out-of-band messages so the counts remain accurate.

## Events

Every durable mutation writes one event to `.tandem/events/<actor-id>.jsonl`; reads never write. The required envelope is:

```json
{"ts":"...","seq":4,"actor":"...","event":"task.updated","id":"task-12","data":{"fields":["tags"]}}
```

Required fields are `ts`, `seq`, `actor`, `event`, `id`, and structured event-specific `data`. Full bodies are never copied into events.

## Sync

A Git-backed board synchronizes through the repository's `tandem` branch on its remote (`git config tandem.remote`, else `origin`, else the only remote). Source commits never contain the board, so board changes never stage, commit, or block source-branch operations.

Every board commit (sync, safety copy, migration) is authored and committed with the repository's effective Git identity, `git config user.name` and `user.email`, so remotes that check commit authors accept it. A field that is not configured falls back to `Tandem` or `tandem@localhost`; `GIT_AUTHOR_*` and `GIT_COMMITTER_*` environment variables are ignored. The commit identity is Git metadata only: it is unrelated to the checkout-local event actor identity.

Local state lives in the Git directory: `refs/tandem/pending` (safety copy of the latest local snapshot), `refs/tandem/base` (the last `tandem` commit merged), `refs/tandem/remote` (last fetched tip), and private files under `<git-common-dir>/tandem/` (lock, index, open conflicts, status).

One sync, under the board lock:

1. Restore board files missing without a Tandem command (after `git clean` or an old checkout) from the safety copy, snapshot the board, and update the safety copy. Only board content syncs: `tandem.md`, top-level `*.toml`, `tasks|decisions|rules|logs/*.md`, and `events/*.jsonl`.
2. Hold back local changes that cannot be published: unparsable files, missing `uid`, `id` not matching the file name, a changed `uid` or published ID, a changed `protocolVersion` or `workspaceId`, and records with an open conflict.
3. Merge base, local, and remote record by record, matching records by `uid` (an archive move is the same record). Changes on one side apply; different fields combine; set-like lists (`tags`, `references`, `blockers`, `relatedFiles`, `supersedes`, `deciders`, `filesChanged`, and each `links.<type>` list) merge as sets; `updatedAt` takes the later value; Markdown bodies merge three-way when they do not overlap; event ledgers merge only when one extends the other. Anything else changed differently on both sides, and archive on one side with an edit on the other, is a conflict: that record keeps the remote version, both versions are preserved locally, and everything else continues to sync. Time never picks a winner and conflict markers are never written.
4. Number provisional records and validate the complete merged board. A local change that would make it invalid is held back.
5. Push without force. A rejected push fetches and merges again. Only after the remote accepts the commit is the result written into the board and `base` advanced.

`tandem sync resolve <id> --keep local|remote|edited` settles a conflict; changes to a conflicted record are refused until then. Offline, changes stay saved and reported as pending. When the `.tandem/tandem.md` present comes from an older commit (protocol 0.3.0 while this clone has sync state), the board is shown read-only with a warning and does not sync; returning to a current commit restores it.

Mutations save the board files. A command that creates a record (`add`, `rules add`, `init`) publishes it immediately so its ID is final. Only `tandem sync` commits, fetches and pushes the board. Reads read the board files as they are, with no fetch and no freshness window; the TUI reads them again when the user acts. Nothing runs while Tandem is closed.

## Migration

`tandem migrate` is the single version-stepping command. It reads the board's `protocolVersion` and runs the matching step; any other version, including an already-current board, fails with a clear error. `--dry-run` reports without changing anything.

**0.4.0 → 0.5.0** converts the active Board in place and bumps `protocolVersion` in the same change. For every active Task (not Decisions, Rules, or Logs) tagged `research` or `papercut` it sets `kind` to that value and removes that tag, removing `tags` when no tag is left. A Task is left unchanged and reported, never guessed, when it carries both tags, already has a different kind (for example an Epic), or is a papercut-tagged Subtask. Archived Logs are never rewritten. On a Git-backed board with a remote the upgraded files are published as one commit on the `tandem` branch on top of the current shared tip (the board must be synced and without conflicts first). If another machine already published the 0.5.0 board, `migrate` instead downloads it, and it refuses if this checkout holds changes that were never synced. A board with no remote, or one that has never been synced, is rewritten locally. Install the new Tandem on every machine before running this step.

**0.3.0 → 0.5.0** converts a 0.3.0 board that source commits track, applying the same tag-to-kind conversion to its active Tasks: it requires a remote without a `tandem` branch, a branch not behind its upstream, and no staged changes; adds a `uid` to every record and `workspaceId`/`migratedFrom` to `tandem.md`; publishes the board as the root commit of the `tandem` branch; moves the checkout's actor identity into its Git directory; and creates one source commit that stops tracking `.tandem/` and ignores it. `--dry-run` reports without changing anything.

On another machine with unpushed or uncommitted 0.3.0 board changes, `tandem migrate --adopt` (before pulling the migration commit) merges them into the shared board from the common legacy base, gives records that were never published provisional IDs so they are renumbered, stores the result in the safety copy, and restores the tracked legacy files so `git pull` can remove them. A machine without local board changes just pulls; its first Tandem command downloads the board.

## CLI contract

The Rust CLI is clap-derived. The exact command tree is documented by generated help and has 31 leaves: `init`; `add task|decision`; `show`; `assignment`; `list`; `search`; `update`; `accord claim|deliver|rework|block|resume|release|fail`; `review`; `complete`; `cancel`; `link add|remove`; `sync`; `sync status|resolve`; `migrate`; `rules list|add|edit|delete|enable|disable`; and `tui`. `-j/--json` is a global flag; `-h/--help` and `-V/--version` are top-level only (`tandem list -V` is an error). JSON success and operational/usage errors are stdout-only envelopes. Human results use stdout and warnings/errors use stderr. Exit codes are 0 success, 1 operational failure, and 2 usage failure. Every mutation's JSON result includes `data.sync`: `{"status":"synced|pending|local-only|not-git","message":...,"renamed":{"<provisional>":"<id>"},"conflicts":[{"id","reason"}],"held":[{"path","reason"}]}` and reports the record's final ID. A mutation that only saves the board reports `pending` with the message `run `tandem sync``, or `not-git` outside a Git repository; a command that creates a record publishes and reports the real sync result. A sync that cannot complete never undoes a saved change and never fails the command; the result is `pending`.

`assignment <task-id> --json` returns the complete current Task and direct milestone definition with an opaque freshness token and derived blocker readiness; assignment nodes also include derived `attemptCount`, `reworkCount`, and `discardedCount`; see [`assignment.md`](assignment.md). A planned validation beginning with `$ ` is a runnable command: after removing the prefix and leading whitespace, the command runs from the Task repository root and exit 0 passes. Other planned validations are manual checks. Assignment JSON classifies each item as `{ "kind": "command" | "manual", "text": "..." }` and strips `$ ` from command text; `show --json` preserves the raw validation strings. Adapters should require captured command output for command entries and may refuse integration on a non-zero exit. Tandem does not execute these commands, and Tasks with no command entries are unaffected. `add task` and `update` accept `--kind epic|research|papercut`; `list` and `search` accept one `--kind` value with the same validation. `list` and `search` support `--scope active|archived|all`, defaulting to active. `update` never mutates state, assignee, or Accord status. Repeated list values replace the complete list; absent values remain unchanged; `--clear` removes lists and optional scalars. `link add|remove <id> <type> <target>` edits typed links, `list --link <type> --linked-to <id>` filters on them, and `complete <id> --fixed-by <target> [--note <text>]` resolves a Task as fixed by another record (see [`links.md`](links.md)). Human prose accepts leading hyphens while typed IDs, enums, and numbers remain strict.

There is no `upgrade`, `move`, `version`, or `checkpoint` command, `log`, `decision`, or `papercut` command family, compatibility parser, or fallback. `migrate` converts 0.3.0 and 0.4.0 boards once.
