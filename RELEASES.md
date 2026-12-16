# Tandem releases

Curated release notes for published Tandem versions. Add one meaningful `## X.Y.Z` section while preparing a release; `just release X.Y.Z` verifies that cargo-dist includes that section in the GitHub Release body. Detailed task, commit, and log history remains in Tandem.

## 0.24.1

Protocol remains 0.5.0; existing boards need no migration.

### Fixed

- `tandem list --json` rows carry `resolution` again: `{outcome, note, filesChanged, reviewer}` for an archived Task, `null` for active records and Decisions, matching `show`. 0.24.0 shipped without it, which broke consumers that read how an archived Task was closed; `outcome` is unchanged.

## 0.24.0

Protocol remains 0.5.0; existing boards need no migration.

### Added

- `tandem show ID --children` lists a record's children under the usual header with the child's state, Accord status, newest ledger event and title, in exactly the order `show --json` already returns them. `--children --json` adds `lastLog` (`ts`, `event`, and the event's own detail) to each child entry; a rule ID is refused as a usage error.
- `tandem complete ID --summary TEXT --evidence TEXT... [--file-changed PATH...]` delivers and accepts a claimed or rework Task in one locked write, so no separate `accord deliver` and no missing-delivery warning. Without those flags `complete` is unchanged.

### Fixed

- The TUI Logs timeline orders a record's events by the ledger's own sequence (timestamp, then the actor's append sequence), so events recorded in the same second no longer sort by event name.

## 0.23.0

`list --json` now includes `references` on every row, including Subtasks and archived records. It matches `show --json`: stored references are returned unchanged, and a record with none returns `[]`. Protocol remains 0.5.0; no board migration is needed.

## 0.22.0

Protocol remains 0.5.0; existing boards need no migration.

### Changed

- A Task tagged `ask` closes only by a human's answer: `complete` and `cancel` refuse it unless a nonblank `--reviewer` is given, with "an ask closes only by Algorant's answer: deliver it instead (tandem accord deliver)". The check runs before any write. Untagged Tasks and Subtasks close as before, and `answer` keeps closing an ask with its own reviewer.
- Completing an `ask` from the TUI records Algorant as its reviewer.

### Added

- `cancel --reviewer NAME` stores the reviewer in `resolution.reviewer`, as `complete` does.

## 0.21.0

Protocol remains 0.5.0; existing boards need no migration. Tandem is now fully on demand: reads and writes work on the board files alone, and `tandem sync` is the one command that commits, fetches and pushes them.

### Added

- Each `review` creates a fresh opaque question identity; `list` and `show` expose it as `questionId`, with `questionKind` for a Look (`review --kind look`).
- `tandem answer ID --question QID --action reply|decline|accept --note TEXT` answers the exact current Review under the board lock. A missing, stale or already-consumed identity is rejected with `error.code: stale` and no writes. `reply` returns the Task to Working; `decline` archives it canceled/not applied; `accept` completes a delivered Look. The saved `lastAnswer` receipt (`questionId`, `action`, `note`, informational `assignee`) stays readable in `list`, `show` and the answer row, including after archival.

### Changed

- Reads never sync or fetch; writes save the board files and report `pending` until `tandem sync` runs. Commands that create a record (`init`, `add`, `rules add`) still publish it so its ID is final. `list --no-sync` is accepted for compatibility, has no effect, and prints one warning.
- The TUI has no background sync thread and no reload timer: it re-reads changed files when input arrives, and quitting no longer publishes. An idle TUI does nothing.
- Git subprocesses are waited on directly instead of polled every 5 ms, and a read-only command parses the board once per process. Reads and writes are milliseconds on ordinary boards.

## 0.20.0

Protocol remains 0.5.0; existing boards need no migration. Upgrade every client that shares a board: 0.19 and older reject Tasks without acceptance criteria.

### Added

- `tandem add task TITLE --claim NAME` creates a Task already in progress and claimed by NAME, in one step.
- `list --json` items carry `blockedNote` (the reason a blocked Accord is waiting), `question` (the validation note), `archivedAt` and `outcome`, each `null` when absent.

### Changed

- Acceptance criteria are optional for every Task kind, at creation and on update; fill them in as the work becomes clear.
- `review ID --note TEXT` no longer needs `--criterion`; when given, it must still match an acceptance criterion.
- `accord rework ID --note TEXT` on a Task in validation returns it to work, clears the validation fields and records the note under `## Feedback`, whether or not the Task was delivered.

## 0.19.0

Protocol remains 0.5.0; existing boards need no migration.

### Removed

- `tandem web`, the local read-only browser view, and its `/api/v1` HTTP interface are gone. Running `tandem web` now fails as an unknown command. Use `tandem tui` to browse a board and the CLI with `--json` for scripts; board records, sync and the single-binary install are unchanged.
- The `just web` shortcut and the web JavaScript release check are removed, and the binary no longer depends on an HTTP server.

### Documentation

- The TUI guide no longer covers a web view, and the old `/web/` docs address now opens the TUI guide.

## 0.17.7

Protocol remains 0.5.0; existing boards need no migration.

### Changed

- Board sync commits are written as `tandem: sync` without a machine name. The public board branch no longer publishes the hostname in its history; existing commits keep the names they already have.

### Documentation

- The README leads with a banner and links to the docs instead of restating them; the release checklist points at the current capability pages rather than an inventory that drifts.

## 0.17.6

Protocol remains 0.5.0; existing boards need no migration.

### Added

- `tandem list --no-sync` reads the local board without refreshing it: no Git fetch, push or sync work. Windows and dashboards that poll many boards can display state without each read paying for a board sync.
- `tandem list --json` items now carry the record's type, kind, title, location, state, priority, effort, assignee, parentId, tags, accordStatus and updatedAt, so one call per board answers a display's needs. `id` and `title` keep their previous positions and meaning.

### Fixed

- Herdra's window can read a dozen boards each minute without spawning a board sync per read. It consumes `list --no-sync --json` once per board and leaves syncing to each board's owner.

## 0.17.5

Protocol remains 0.5.0; existing boards need no migration. Running clients keep their old code until restarted.

### Fixed

- Git sync timeouts now terminate the owned Git/SSH process group before draining output. A stuck SSH descendant can no longer keep the Board locked indefinitely after its Git parent times out.
- Concurrent `rules add` commands resolve the final published rule ID even when another sync numbered the rule. If resolution fails after saving, the command retains success and reports a warning.
- The release checklist points to current capability documentation and explains how mise users can bypass a stale versions host and verify a just-published upgrade.

## 0.17.4

Protocol remains 0.5.0; existing boards need no migration.

### Added

- A workspace can open its TUI Board with some tags hidden: add `[board] hide_tags = ["work"]` to `.tandem/config.toml`. The filter bar shows `hiding #work`, and **Show hidden tags** under `f` shows them for the session. `tandem list`, `tandem search` and `tandem web` are not filtered; older Tandem versions ignore the setting.

## 0.17.3

Protocol remains 0.5.0; existing boards need no migration.

### Added

- Fresh workspaces start with six categorized coordination rules. Initialization reports them and adds a rules pointer only to existing `AGENTS.md` and `CLAUDE.md` files.
- Rules can be turned on or off without deletion through the CLI or TUI keyboard/mouse controls. Guidance reads include enabled rules by default; disabled records remain available in the TUI and `tandem rules list --all`.

### Fixed

- Idle TUIs skip unchanged background Git snapshots instead of repeatedly rebuilding board trees. Two-second local checks and periodic remote refresh continue.

## 0.17.2

Tandem v0.17.2 lets boards sync to remotes that check commit authors. Protocol remains 0.5.0; current boards need no migration.

### Fixed

- Board commits on the `tandem` branch now use the repository's `git config user.name` and `user.email` as author and committer instead of the fixed `Tandem <tandem@localhost>`. Remotes with author push rules, such as GitLab's "author is not a member" check, no longer reject every sync, so records created there get their permanent numbers. Without a configured identity, the old `Tandem <tandem@localhost>` fallback still applies.

**After upgrading:** restart running TUI or web views on affected boards, then run `tandem sync`; records still carrying temporary `task-new-*` IDs are numbered on that first successful sync.

## 0.17.1

Tandem v0.17.1 fixes mutation refusals and concurrent creation responses, and replaces the public documentation with seven focused pages. Protocol remains 0.5.0; current boards need no migration.

**Upgrade together:** Move every machine and agent sharing a board to 0.17.1 together. Version 0.17.0 skips the new data-only audit events, so its timelines and attempt counts can be incomplete. Verify the binary each agent uses with `tandem --version`, and restart any still-running old clients. No board migration or event-file edits are needed.

### Fixed

- Detectable actor-identity and event-ledger errors are checked before writing or archiving Tasks, Decisions, Accords, Rules, links, and review requests. A refused operation no longer leaves its record changed.
- Concurrent Git-backed Task creation returns the published ID even when another process numbered the record. If final-ID lookup fails after saving, the command still reports success with the known ID and a clear warning.
- New audit events carry the protocol's required structured `data` without a free-text `summary`. Readers retain older summary-only and summary-plus-data history without rewriting ledgers.

### Documentation

- Seven reader-focused pages now cover installation, a real Task-through-Logs quickstart, agents, the TUI and read-only web view, commands, configuration, and independent board sync. Approved diagrams, real product captures, and the teaser replace placeholders.
- CLI help explains runnable `$ <command>` validations versus unprefixed manual checks. Relevant old documentation URLs redirect to their replacements; maintainer-only pages leave the public site.

## 0.17.0

Tandem v0.17.0 adds a session working set for watching several local boards and switching between their full TUIs. It needs no migration and keeps protocol 0.5.0.

### Added

- Press `w` for session boards, `Ctrl-A` to add an existing board by path, and `Ctrl-D` to remove an inactive entry. The set lives in memory, survives board switches, and is forgotten on exit. Repeat `tandem tui --add-workspace <path>` to seed extra boards for one invocation; no permanent workspace-list file or automatic project discovery is required.
- Selecting a board opens its full existing TUI, including Board, Logs, Rules, Decisions, normal actions and its theme. Symlinks and linked worktrees resolve to the same board entry. Invalid targets leave the current board usable, and old-board sync retirement/final publication runs off the input loop.
- The chooser shows local Task-state counts and bounded in-progress work with assignees as recorded. Delivered work needing triage, explicit Validation and blocked Accords stay distinct. Snapshots refresh on open and about every five seconds while visible; read errors are inline, and closing the chooser stops further summary polling. These are local board records, not live agent/process status or remote-board freshness. Long titles retain attention and assignee information at narrow widths.

### Changed

- External-dependency guidance now makes the existing boundary explicit: `blockers` resolve within one workspace; outside dependencies belong in the Task body, optionally with a URL reference, plus manual `accord block`/`resume`. References do not enforce readiness, and external completion never resumes a Task automatically.
- The site has the new Tandem mark and favicon, refreshed hero and social card, and a light-theme logo variant.
- The repository README includes machine-readable project-description metadata for agent integrations.

### Fixed

- A Task completed without optional `--note` no longer fails TUI archive validation. `resolution.note` and `resolution.reviewer` are optional; required archive timestamps and outcomes remain validated. Existing archived records need no edits.

## 0.16.3

Tandem v0.16.3 fixes two ways a board could get stuck and brings the CLI reference up to date. It needs no migration and keeps protocol 0.5.0.

### Fixed

- `update <subtask> --clear parent` is refused before writing, like any other reparenting that would change a record's role. Previously it wrote a Subtask without a parent, which made the board invalid.
- A local record that parses but would make the shared board invalid no longer blocks every command. On a board synced to a remote, reads use the shared version of that record and warn with the file name; a record that was never shared is skipped. Other records can still be added and updated, and changing the held record is refused with a repair hint.
- `tandem sync status` now lists these held edits with their reason and a `resolve:` line, matching `tandem sync`. JSON `held` entries carry `{path, reason, id}`.
- `tandem sync resolve <id> --keep remote` repairs a held record: it restores the shared version, or removes a record that was never shared. `--keep local` and `--keep edited` refuse a held record.

### Changed

- The CLI reference, concepts, and guides now describe the current commands and lifecycle: `accord deliver` requires evidence and leaves the Task in progress, `review` with an exact acceptance criterion is the only route to validation, and `complete` accepts a delivered Accord. Removed commands such as `move`, `log`, and `accord accept` are no longer documented.

## 0.16.2

Tandem v0.16.2 splits every TUI Board tab into Standard, Research, and Papercuts sections. It needs no migration and keeps protocol 0.5.0.

### Changed

- TUI Board tabs are ALL, TODO, IN PROGRESS, and VALIDATION. Each tab shows Standard, Research, and Papercuts sections for that state, with counts; empty sections are hidden and navigation skips the section headers. Standard keeps the parent/child tree. Research and Papercuts are flat lists, and a Task with a parent shows it.
- `add` and `update --parent` warn when a research or papercut Task is placed under a parent, recommending a root Task linked with `tandem link add <id> relates-to <parent>`. The placement is still allowed.
- `add task` now prints its warnings, such as a missing reference, in human output.

### Removed

- The TUI RESEARCH and PAPERCUTS Board tabs. The sections replace them.

## 0.16.1

Tandem v0.16.1 groups the web Board into Standard, Research, and Papercuts lanes. It needs no migration and keeps protocol 0.5.0.

### Changed

- The `tandem web` Board shows three stacked lanes, Standard, Research, and Papercuts, derived from each Task's `kind`. Each lane has a count; an empty lane collapses to its header, and a lane you collapse stays collapsed across refreshes. A research or papercut Task nested under another parent appears in its own lane with its parent shown. Epics stay in Standard with their child count.
- Rows on the web Board carry a state badge in place of per-state columns. The state, priority, and text filters are unchanged.
- Decisions no longer appear on the web Board; they remain on their own tab.

### Removed

- The `pi-tandem` adapter. Integrations call the `tandem` CLI directly and consume its `--json` output.

## 0.16.0

Tandem v0.16.0 makes research and papercut first-class Task kinds and adds typed links between records. This is protocol 0.5.0; existing boards are converted once with `tandem migrate`.

### Breaking changes

- Protocol 0.5.0. Older Tandem versions cannot read a 0.5.0 board. Every machine that shares a board must run v0.16.0 before that board is migrated and synced; then run `tandem migrate` once per board. Until it is migrated, a 0.4.0 board refuses other commands and names this step.
- Research and papercut work is classified only by `kind`. The `research` and `papercut` tags no longer mean anything special, and Tandem no longer reads them as kinds anywhere.
- The TUI papercut inbox (`i`) is removed. Papercuts have their own Board tab instead.

### Added

- `research` and `papercut` Task kinds, next to `epic`. A papercut needs only a title, defaults to `priority: low`, and may be a root Task or a direct Epic child, but never a Subtask. Research may sit anywhere.
- `--kind` on `list` and `search`. `tandem assignment --json` reports `kind` for the root and each milestone.
- `tandem migrate` upgrades a 0.4.0 board in place. Active Board Tasks tagged `research` or `papercut` gain the matching kind, and the tag is removed. Ambiguous records are reported and left unchanged, and archived Logs are not touched. A synced board publishes the upgrade as one change that other machines receive on their next sync.
- Typed links between records: `relates-to`, `duplicates`, `fixed-by`, `fixes`, and `supersedes`. Manage them with `tandem link add|remove`, filter with `list --link` and `--linked-to`, and see outgoing and incoming links in `show`. `references` stays as untyped context.
- `tandem complete <id> --fixed-by <record>` closes a Task as fixed by another record and records the link. `complete` also accepts `--note`.

### Changed

- TUI Board tabs are now ALL (the default), then each workflow state, then RESEARCH and PAPERCUTS. The kind tabs list matching Tasks from every state, each with its parent. Kind badges and the `f` kind filter come from `kind`.
- `add` requires `--acceptance` for every kind except papercut, and only a papercut may clear its acceptance.

## 0.15.0

Tandem v0.15.0 syncs each repository's board through its own `tandem` branch, so working on several machines no longer produces ID collisions or blocked pulls. This is protocol 0.4.0; existing boards are converted once with `tandem migrate`.

### Added

- The board syncs through a Tandem-managed `tandem` branch on the repository's existing remote, separate from source commits. Changes publish immediately, reads older than a minute refresh first, and the TUI and web view sync in the background. Offline changes are saved and publish on the next use.
- Every record has a permanent `uid`. IDs stay sequential: a record created while it cannot sync shows a temporary `task-new-…` ID and gets its number on first sync, with references rewritten. Temporary IDs keep working in commands.
- Changes from different machines merge record by record. Only a contradiction on one record, such as two different titles or completing a Task on one machine while editing it on another, waits for `tandem sync resolve <id> --keep local|remote|edited`; everything else keeps syncing.
- `tandem sync`, `tandem sync status`, and `tandem sync resolve`.
- `tandem migrate` moves a 0.3.0 board to the `tandem` branch in one source commit; `tandem migrate --adopt` brings over another machine's unpushed board changes and renumbers records that were never published.
- A local safety copy restores unsynced board changes after `git clean` or checking out an older commit. Hand edits to `.tandem/` sync; edits that cannot be published stay local with the reason.
- A fresh clone downloads the board on its first Tandem command, and every linked worktree uses the main worktree's board.

### Changed

- `.tandem/` is no longer tracked by source commits, and board changes never appear in `git status`. Each checkout's actor identity moves to its Git directory.
- Mutation JSON reports `data.sync` instead of `data.checkpoint` and always returns the record's final ID.

### Removed

- `tandem checkpoint` and `tandem checkpoint --consolidate`.

## 0.14.1

Tandem v0.14.1 lets checkpoints work in repositories that intentionally keep `.tandem/` out of Git.

### Fixed

- `tandem checkpoint` and `tandem checkpoint --consolidate` no longer fail at `git add` when the owning `.tandem/` directory is Git-ignored (via `.gitignore` or `.git/info/exclude`) and has no tracked, indexed, or un-ignored files. Plain checkpoint reports `status: "clean"` with `localOnly: true`; consolidation skips only the flush, still enforces every upstream, ancestry, range, ref, worktree, and in-progress-operation guard, refuses if eligible checkpoint commits are in the unpushed range, and reports `status: "consolidated"` with `localOnly: true` and HEAD unchanged. Ignored files are never force-added, and HEAD, the index, and ignored bytes are left untouched.
- Repositories that track any `.tandem/` file keep the existing staging, checkpoint, and consolidation behavior and JSON output unchanged.

## 0.14.0

Tandem v0.14.0 gives the TUI Board user-controlled ordering and collapsed-by-default hierarchy.

### Added

- `s` on the Board cycles session-only sort modes: ID ascending (default), ID descending, newest created, recently updated, and priority (then ID). The active mode applies at every hierarchy level in both State and Epic Board, keeps state grouping, and is shown in the Board command line.

### Changed

- The Board no longer defaults to newest-first; it opens in numeric ID ascending order.
- State Board rows with children start collapsed and open only by explicit Enter or click, including when filters are active. Cross-state parents are no longer forced open, and a collapsed row shows how many pane- or filter-matching descendants it hides.

### Fixed

- Enter now reliably collapses a parent that was previously auto-expanded, and the status message reports the actual resulting state.

## 0.13.7

Tandem v0.13.7 adds an explicit push-boundary consolidation for unpushed metadata checkpoints.

### Added

- `tandem checkpoint --consolidate` first flushes pending `.tandem/` changes, then combines eligible fixed-subject, metadata-only commits in `@{upstream}..HEAD` into one final checkpoint after replaying real commits in order. The resulting HEAD tree matches the flushed tree; JSON reports the old and new HEAD and the number collapsed.
- Consolidation refuses rather than rewriting when an upstream is missing or diverged, a merge or real metadata edit is in range, a Git operation is active, or another local branch or linked worktree is based in the range. A pending flush can still append one ordinary checkpoint before a refusal.
- Unrelated staged changes, unstaged edits, and untracked files survive consolidation unchanged, including on dirty Worktrunk targets. Plain `tandem checkpoint` and lifecycle writes remain forward-only; the new option is for the host's push boundary only, not automatic per mutation. Host adapter wiring remains a separate concern.

## 0.13.6

Tandem v0.13.6 restores quiet metadata batching without rewriting existing Git history.

### Fixed

- Task, Accord, review, and completion activity persists records and events immediately without automatically staging, committing, amending, rebasing, folding, or reconciling Git history.
- `tandem checkpoint` is now a forward-only flush: it batches pending `.tandem/` additions, modifications, and deletions into one ordinary metadata commit, leaves existing commits and unrelated Git state untouched, and creates nothing when metadata is clean.
- Source-only Worker integration was verified with installed Worktrunk over pending target metadata. Genuine overlapping metadata edits still surface as conflicts instead of being silently resolved.

### Known limitation

- Automatic checkpoint invocation at host commit/push boundaries requires the separate Pi adapter handoff documented in `plan/task-40-pi-handoff.md`; this release provides the native contract but does not claim that adapter wiring is complete.

## 0.13.5

Tandem v0.13.5 adds an explicit native checkpoint for commit and push workflows.

### Added

- `tandem checkpoint` flushes pending owning `.tandem/` changes through Tandem's existing locked checkpointer without fabricating a lifecycle transition. The supported adapter order is: create the real source commit, checkpoint, require clean `.tandem`, then push.
- JSON callers receive the lifecycle-compatible checkpoint object under `data.checkpoint`. Standalone checkpoint failures exit 1 with a structured `checkpoint` error so shell and adapter workflows fail closed.
- The flush preserves the existing safety contract: unpushed non-merge source commits keep their subject, pushed and merge commits are never amended, unrelated Git state is untouched, clean runs are idempotent, and metadata-only work keeps at most one rolling checkpoint.

## 0.13.4

Tandem v0.13.4 keeps unpushed git history to real commit messages. Board files ride in those commits instead of a stack of `chore(tandem): checkpoint metadata` commits.

### Fixed

- Assignment-boundary checkpoints put `.tandem/` into the last unpushed commit and keep that commit's message. Leftover unpushed Tandem-only chores fold into the neighboring real commit. Pushed commits and merges are not rewritten. Unrelated staged, unstaged, and untracked files stay untouched.
- Board and Logs list newest work first. Logs sort and display `archivedAt` (with a legacy `completedAt` fallback), so protocol 0.3.0 archives no longer appear in sequential ID order with `completed unknown`.

## 0.13.3

Tandem v0.13.3 stops assignment checkpoints from flooding unpushed history with adjacent metadata commits.

### Changed

- Assignment-boundary Git checkpoints amend Tandem's own unpushed `.tandem/`-only HEAD instead of always creating a new `chore(tandem): checkpoint metadata` commit. Unrelated staged, unstaged, and untracked files stay untouched. Pushed commits and ordinary work commits are never rewritten.
- When a rewrite is safe, the same boundary collapses leftover adjacent Tandem-only checkpoint runs in the unpushed range. A `meta / source / meta` sandwich stays; metadata is never folded into a source commit.
- Lifecycle JSON reports `amended` only when HEAD was amended and `consolidated` as the number of runs collapsed. Adapters must accept `amended: true` and must not run their own checkpoint or history-tidy path.
- `just tidy-history` is removed. The supported workflow is ordinary Tandem lifecycle calls plus `git push`.

## 0.13.2

Tandem v0.13.2 fixes Decision editing, Papercuts navigation, and completion diagnostics.

### Fixed

- Common `update` edits Decision metadata, preserves historical decision dates, and avoids writes for unchanged requests. Invalid statuses and conflicting edits fail without modifying records.
- Successful `init --json` returns a JSON envelope instead of empty output.
- Review requires an exact current acceptance criterion; invalid requests leave records, events, and Git unchanged.
- The Board Papercuts view lists every matching task, including nested tasks, with parent context. Papercuts also appear in workflow-state tabs; filtered counts are explicit, and reload preserves the selected view and record.
- Legacy embedded-rule warnings remain readable in the Rules view instead of disappearing in the transient footer. Compact layouts keep active rules navigable.
- Epics with a nonempty hierarchy of completed, archived children close without a redundant parent-delivery warning. Active descendants and blockers still prevent closure; child-based closure does not fabricate parent delivery or evidence.

## 0.13.1

Tandem v0.13.1 makes artifact references usable across the CLI, web interface, and TUI.

### Fixed

- References accept absolute HTTP(S) URLs without unresolved-target warnings; missing document IDs still warn. Archived Logs no longer emit reference warnings.
- Web detail opens URL references as external links while preserving internal navigation for document IDs.
- Board task detail shows a References row, wraps long values, and omits the row when empty.
- Decision creation includes unresolved-reference warnings in its JSON response.

## 0.13.0

Tandem v0.13.0 makes Accord history and assignment validation visible to native clients and the TUI.

### Added

- Accord releases record a `reassign` or `discarded` disposition, and native reads derive attempt, rework, and discarded counts from the event history.
- `assignment --json` classifies `$ ` validations as runnable commands while preserving raw validation strings in `show --json`.
- Board and Logs detail panes show Accord history counts. Board detail is reachable with `d` and advertises the toggle in its footer.

### Changed

- Released Tasks return to workflow state `todo` with `accordStatus: ready`, making them claimable again.
- Runnable validation commands are defined as executing from the Task repository root; Tandem classifies them but does not execute them.

### Fixed

- Invalid Accord release dispositions now use the CLI usage exit code 2.

## 0.12.4

Tandem v0.12.4 makes assignment workflows usable natively, with complete assignment reads, TUI lifecycle actions, and Git checkpoints at work boundaries.

### Added

- `tandem assignment <task-id> --json` returns complete Task and milestone definitions, blocker details, and an opaque scope token that stays stable during ordinary progress.
- The TUI's `a` Actions menu supports claim, deliver, block, resume, and completion. Task details show acceptance, blockers, milestone progress, and final evidence, with distinct completed, canceled, and failed outcomes.
- Native Git checkpoints commit only the owning `.tandem` path at assignment lifecycle boundaries. Milestone and Epic updates persist immediately but batch until an assignment boundary. Checkpoints never amend existing commits and preserve unrelated staged and working-tree changes.

### Fixed

- Delivery rejects missing or blank evidence before writing records or events. TUI evidence preserves commas in prose and retains entered values after errors.
- Git hooks can read Tandem without deadlocking. Checkpoint failures are reported separately from successful record writes, with the distinction visible even in narrow TUI footers.
- The project-local Pi adapter uses Pi's default tool rendering instead of importing a machine-specific UI module.

### Changed

- `just dev` now builds release mode and opens a fresh Git-backed sandbox; `just dev-project` explicitly targets real project records. `just dev-check` runs tests and a native workflow smoke check.
- Integrations must not run their own checkpoint automation alongside the new native path. Lifecycle JSON results expose `recordWritten` and `checkpoint`; after a checkpoint failure, do not replay the successful lifecycle action.

## 0.12.3

Tandem v0.12.3 fixes two silent-zero defects: the TUI Decisions view now loads decision documents, and workspaces with pre-cutover embedded rules get a visible diagnostic instead of an empty list.

### Fixed

- The TUI Decisions tab lists every document in `.tandem/decisions/`, matching `tandem list --type decision`. Reload only read board documents, so the tab always showed zero. The reload fingerprint now covers the decisions directory, so decisions created or edited outside the running TUI appear after the reload interval. Board filtering is unchanged.
- `tandem rules list` and the TUI Rules view warn when `tandem.md` still carries a populated `rules:` block. The warning names the legacy location and states plainly that those rules are not active, instead of reporting zero rules silently. The same warning is present in the `--json` envelope. Embedded rules are not auto-migrated; move them to individual files under `.tandem/rules/`.

## 0.12.2

Tandem v0.12.2 repairs the accord and read paths left incomplete by the 0.12.0 cutover. Acceptance criteria no longer disappear when work starts, `show` returns a usable record again, and the accord block has one shape.

### Fixed

- Acceptance criteria survive the accord lifecycle. `claim` and every later transition rewrote the accord block without `accord.acceptance`, silently destroying the criteria a Task was created with. Escalation to validation then had no criterion to reference.
- `update --acceptance`, `--constraint`, and `--validation` write their values. The flags were parsed and discarded while the CLI reported success.
- `update` reports the fields it actually changed, or that nothing changed. It previously printed `Updated <id>` even when it wrote nothing, contradicting its own JSON `changes` array.
- `show --json` returns the full record: frontmatter, body, the whole accord including acceptance criteria, parent and children, validation, resolution, decision metadata, and `location`. It previously returned only `id`, `type`, and `title`, leaving no read path for machine consumers.
- `list --assignee` matches claimed work. Claim wrote `accord.assignee` while the filter read the top-level `assignee`, so filtering by assignee returned nothing.
- Document IDs sort numerically. `task-10` sorted between `task-1` and `task-2` everywhere IDs were ordered: the Board, `list`, `search`, logs, decisions, and the web read API.

### Changed

- Ownership is the top-level `assignee` only, as specified. `claim` sets it, `release` clears it, and `accord.assignee` is removed.
- `accord.validation` is a flat list of strings, matching `acceptance` and `constraints`. The nested `validation.commands` form and the `accord.validations` spelling are removed. Creation and transitions now render the accord block through one code path, so the shape cannot drift.
- The TUI no longer offers "Request human validation" on an active task. Escalation is an agent asking a human for judgment, and `tandem review <id> --criterion --note` is that path. Accept and archive and Request changes on delivered work are unchanged.
- Human `show` output is a short identity-and-status block: ID, type, title, location, state, accord, assignee. The TUI remains the human read surface.

### Compatibility

- Tasks claimed under 0.12.0 or 0.12.1 have no acceptance criteria left in the file. Restore them with `tandem update <id> --acceptance <text>`, which now works.
- Records written before this release carry `accord.assignee` and, after any transition, `validation.commands`. Neither is read anymore. Active Tasks recover their assignee on the next `claim`; archived Logs will display none. Re-supply planned validation with `tandem update <id> --validation <text>` where it matters.

## 0.12.1

Tandem v0.12.1 fixes two storage defects found while migrating a workspace to the protocol 0.3.0 cutover.

### Fixed

- `tandem add decision` now writes decision documents to `.tandem/decisions/` instead of `.tandem/tasks/`, and no longer writes a manual `date` field (dates are automatic; `decidedAt` is set when a Decision reaches accepted or rejected).
- Rules are now stored one file per rule under `.tandem/rules/` with composite ids such as `always-12`. `rules add|edit|delete` operate on the per-file store, `rules edit` supports `--clear source`, and `rules list` prints composite ids and filters by category. The TUI Rules view and web rules API read the same files.

### Compatibility

- Rules created with 0.12.0 live in the workspace config (`tandem.md`) with flat numeric ids. Workspaces that added rules under 0.12.0 should recreate them with `tandem rules add` so they land in the new per-file store, then remove the `rules:` block from `tandem.md`.
- Deadline-adjacent `tandem update` for decision documents is unchanged in this release.

## 0.12.0

Tandem v0.12.0 is the protocol 0.3.0 cutover: a rewritten clap-derived CLI, a new storage layout, and mandatory work agreements. The full contract is recorded in `decision-12`. This is a **breaking** release — read Compatibility before upgrading.

### Protocol

- Protocol version `0.3.0` with a new workspace layout: `.tandem/tasks/`, `decisions/`, `rules/`, `logs/`, and per-actor `events/`. "Board" is now a UI concept, not a directory.
- Every active Task carries a mandatory Accord with at least one acceptance criterion. `claim` assigns; `deliver` requires a summary and evidence; `complete` accepts a delivered Accord and archives atomically; `fail` archives as failed; `release` returns work to `ready`; `resume` unblocks.
- Task state is `todo`, `in-progress`, `validation`. Validation is entered only through explicit human escalation (`review <id> --criterion --note`); the `review.status` field is removed.
- Papercuts are low-priority Tasks tagged `papercut`, with a dedicated TUI section and tag filtering.
- Archived Logs preserve the full Task and Accord plus minimal `resolution{outcome,note,reviewer}` metadata; delivery evidence is not duplicated.
- Rules live one per Markdown file in `.tandem/rules/` with composite IDs (`always-12`). Decisions remain first-class ADR records with automatic dates.
- Every durable mutation appends a structured per-actor event.

### CLI

- The handwritten parser is replaced by a clap-derived model: 23 invocable commands, generated help on all 27 root/family/leaf surfaces, and global `-h/--help`, `-V/--version`, `-j/--json`. Every removed command and flag now fails with usage.
- Typed `add task|decision`; unified `show`/`list`/`search`/`update` across Tasks, Decisions, and Rules with `--scope active|archived|all`.
- `update` is deterministic: repeated flags replace the whole list, absent means unchanged, `--clear <field>` removes a value. Prose accepts leading hyphens; repeated scalar options are usage errors.
- Accord lifecycle `claim|deliver|rework|block|resume|release|fail`; `review` escalates to exceptional human validation; `complete` accepts and archives; `cancel`/`fail` archive with reasons.
- One global JSON envelope for success and failure with stable error codes; human results on stdout, warnings/errors on stderr; exit codes 0/1/2.
- Landing page restored to a grouped, descriptive command reference.

### TUI

- Four top-level views (Board, Logs, Rules, Decisions) preserved; Board gains a fourth section, Papercuts, derived from tagged Tasks and navigable by keyboard and mouse like the others.
- Quick-add and direct state movement are removed; Validation is adapted to exceptional review, accept→archive, and request-changes.
- Themes, mouse, hot reload, `$EDITOR`, and the State/Epic arrangement stay.

### Web

- The read-only web interface serves the 0.3.0 read models (resolution + validation surfaces; Papercuts as tagged Tasks).

### Fixed

- `<command> --help` now works on every surface — previously only 2 of 46 (papercut-1).
- Metadata lists can now be replaced and cleared via deterministic update + `--clear` (papercut-9).
- The TUI Papercuts section was not Tab-reachable or clickable; it is now a full peer section (papercut-10).
- The landing page had collapsed to four bare lines; grouped descriptions restored (papercut-11).
- Retained Add/quick-add and direct-Move actions from the previous TUI are fully removed (papercut-12).

### Compatibility

- **Breaking:** the new binary supports protocol `0.3.0` workspaces only. There is no `upgrade`/`migrate` command, converter, backup, or compatibility reader; older workspaces fail clearly. Migrating an existing workspace's coordination data is project-owner work, handled workspace by workspace.
- Removed commands: `upgrade`, `move`, `log list|show|search`, `decision list|show|update|withdraw`, `papercut add|list|show|resolve`, `version`, and `accord accept`.
- Removed flags: `--description` (now `--body`), `update --state` / `--parent-id` / `--parentId`, per-command `--json` (now global), and the Decision prose flags `--context`/`--consequence`/`--alternative`/`--date`.
- Scripts and integrations need updating to the new grammar and JSON envelope; the Pi adapter overhaul is tracked separately.

## 0.11.0

Tandem v0.11.0 changes what `validation` means. It is no longer where delivered work waits by default; it now marks work that a human was explicitly asked to look at.

### Protocol

- Accord actions no longer move workflow state, with two exceptions: `claim` moves `todo` to `in-progress`, and `rework` on a task in `validation` returns it to `in-progress` and clears the pending review. `deliver`, `accept`, `block`, and `fail` leave workflow state untouched.
- `review.status: pending` is the only entrance to `validation`. Adding a task directly in `validation`, or moving one there without a pending review, is rejected as `E067`.
- A task may remain in `validation` with an accepted review while awaiting completion.
- Completing a task with `review.status: pending` is now an error. Completing one with no review is silent; the previous `W020` warning is removed.
- Review requests are independent of accord status and are limited to the delegated Task boundary. Subtasks cannot be reviewed; Epics are exempt.
- `review.status: not-ready` is readable but is no longer produced by any command, matching how `accord: ready` is already treated.

### CLI

- New `tandem review request|accept|changes|reject <id>`. `request` sets `review.status: pending` and enters `validation`. `changes` and `reject` both resolve the review and return the task to `in-progress`, differing in recorded status and meaning rather than mechanics.

### TUI

- Board rows distinguish delivered work awaiting triage from work still in progress. A row in `validation` shows its pending review rather than a redundant delivered accord.
- A `Delivered · untriaged` Board filter lists work that has been delivered but not yet triaged.
- Draws are wrapped in synchronized output, removing tearing during redraw.

### Fixed

- A tracked `.tandem/actor-id` is now rejected with an actionable error naming `git rm --cached`. Committing that file gave every clone one identity, so parallel machines allocated the same event sequence numbers and collided at merge time. `git check-ignore` alone could not detect this, because ignore rules never apply to tracked files.
- After writing its ignore pattern, Tandem verifies the pattern actually took effect. A repository `.gitignore` negation can override `.git/info/exclude`, which previously went unnoticed.

### Upgrading

Existing workspaces keep working, but boards built under the previous behavior may hold tasks sitting in `validation` without a pending review. Those tasks are readable and completable; they simply no longer match how work reaches `validation`. Move them back to `in-progress`, or request a review if one is genuinely wanted.

Scripts that relied on `tandem accord deliver` or `accept` moving a task into `validation` need updating. Use `tandem review request` to escalate work to a human, and `tandem complete` directly for objective work.

## 0.10.3

Tandem v0.10.3 restores fast loading for the local read-only web interface on established workspaces.

### Fixed

- Web reference validation now reuses the Board and Log hierarchy already loaded in memory instead of rereading and reparsing every document for every loose reference.
- References to Papercuts still resolve through canonical Papercut filenames without parsing their contents, so malformed Papercuts remain isolated from unrelated Board and web reads.
- Project-scale `/api/v1/project` responses that previously exceeded 30 seconds returned in about 120–161 ms during release validation on the Tandem and Pi workspaces.

## 0.10.2

Tandem v0.10.2 stops active work from being stranded under archived parents.

### Protocol

- Completing or archiving a task now requires every descendant to be resolved first. This covers both an Epic with active child Tasks and a Task with active Subtasks, and matches the behavior `tandem cancel` already had.
- Creating a task under a parent that already lives in `.tandem/logs/` is rejected.

### Fixed

- `tandem complete` no longer archives a parent while its Subtasks stay active on the Board. Those children previously remained on the Board with no warning and no reachable parent, and could contradict the parent's own completion summary. Documents already in that state remain completable and cancelable, so existing workspaces stay repairable.

## 0.10.1

Tandem v0.10.1 makes Papercuts visible during terminal work and improves the consistency and responsiveness of the TUI.

### TUI

- A compact global `Papercuts N` indicator opens a read-only Papercuts list and detail panel without adding another main view or Board state.
- A coherent fixed input model replaces conflicting case-sensitive shortcuts with explicit Board filter, move, and Validation pickers.
- The universal `?` reference groups global, navigation, view, dialog, utility, and mouse controls and is available from every non-text surface.
- Board chrome uses one concise command footer, avoids repeated state and row counts, and uses `Enter` as the single row activation key.

### Fixed

- The Logs view no longer continuously redraws and rebuilds every archived row while idle. Event-driven rendering and visible-viewport projection reduce idle CPU from the previous project-scale growth to about 1% with 250 Logs in the release benchmark.
- Logs keyboard and mouse selection retain absolute filtered-result positions while only visible rows are projected.
- External-change reloads and transient status expiry continue to wake and redraw the TUI on their deadlines.

### Developer validation

- `just bench-tui-idle` generates temporary 10, 50, 100, and 250-Log workspaces and measures the real release TUI through a drained fixed-size PTY on Linux.
- Caller-supplied benchmark preview paths are never replaced or deleted when they already exist.

## 0.10.0

Tandem v0.10.0 introduces Papercuts: a lightweight project inbox for preserving small, non-blocking friction without interrupting active work.

### Features

- New `tandem papercut add|list|show|resolve` commands record and manage project-local Papercuts.
- Papercuts use lightweight Markdown records under `.tandem/papercuts/` with stable IDs, optional tags and references, free-form context, and resolution notes.
- Global `tandem search` finds Papercut titles, bodies, tags, references, statuses, and resolution notes.
- Tasks and Decisions can reference Papercuts without adding Papercuts to Tandem's document hierarchy.
- The bundled `pi-tandem` adapter exposes `tandem_papercut` for agent-driven capture, inspection, and resolution.

### Improvements

- Agent guidance distinguishes notable workflow friction from expected failures, blockers, planned work, Decisions, Rules, and telemetry.
- CLI, workspace, concepts, extensions, adapter, and reference documentation now explain the complete Papercut workflow.

### Compatibility

- Existing workspaces require no migration. `.tandem/papercuts/` is optional and created only when the first Papercut is added.
- Papercuts remain outside the Board, Logs, hierarchy, Accord, review, completion progress, and TUI.

## 0.9.0

Tandem v0.9.0 adds a polished, read-only web interface for viewing a local workspace in the browser.

### Web interface

- `tandem web` serves the current workspace on an automatically selected loopback port and opens it in the default browser; `--port` and `--no-open` support explicit local workflows.
- The browser includes Board and Validation views, task and relationship details, Logs with search, Rules, Decisions, and project health warnings.
- Semantic HTML, a small dependency-free JavaScript client, responsive Verdigris styling, keyboard navigation, reduced-motion support, and light and dark palettes keep the interface fast and accessible.
- Revision polling refreshes changed workspace data while preserving filters, focus, and scroll position.

### Security and architecture

- The server is read-only and loopback-only, validates the Host header, limits methods, targets, bodies, and concurrency, and sends restrictive browser security headers without permissive CORS.
- The embedded server and bundled frontend reuse Tandem's canonical application, project, and protocol layers. They require no database, Node runtime, remote assets, or separate frontend build at runtime.
- `just web` provides a one-command development shortcut from the repository checkout.

## 0.8.4

Tandem v0.8.4 makes the documentation easier to follow and adds common repository work badges to the Board.

### Documentation

- The documentation site now has clearer landing, quick-start, CLI, TUI, workspace, concepts, and extensions pages with a Verdigris-aligned visual treatment and navigation.
- New fully agentic and human-in-the-loop workflow guides show how to use Tandem across different review and delegation models.
- Framework-neutral agent guidance now explains coherent commit boundaries for durable `.tandem` workspace data, prudent local squashing, and shared-history safety.

### TUI and themes

- Board rows now render `BUG`, `FEAT`, and `CHORE` as minimal built-in work badges while project-specific tags remain opt-in.
- Theme-owned orange, sand/beige, and purple tones can be configured or overridden and work with every badge style and terminal no-color mode.
- Default Dark and Verdigris include distinct palettes for the new badges: corrective work uses orange, features use warm sand, and maintenance uses purple.

### Fixed

- Documentation navigation and internal links found during the site overhaul now resolve to the intended current pages.

## 0.8.3

Tandem v0.8.3 defines a framework-neutral contract for agents and integration adapters.

### Agents and adapters

- Universal guidance now explains workspace discovery, authority layers, lifecycle boundaries, context retrieval, and safe adapter behavior without depending on one agent framework.
- Rule categories now have explicit operational meanings: Always requires, Never prohibits, Prefer defines a justified default, and Context supplies non-directive information.
- Mixed directives have classification guidance so narrow conditions do not weaken requirements or prohibitions into Context.
- Adapter implementations remain separate from core Tandem work; future adapter changes use explicit implementation handoffs rather than framework-specific protocol guidance.

## 0.8.1

Tandem v0.8.1 makes project rules easier to scan and read in the TUI.

### Rules view

- Rules use a dense, stable one-line list with category-colored IDs, neutral previews, muted source metadata, and clear selection treatment.
- `Enter` toggles a full-width preview pane that follows keyboard and mouse selection and wraps the complete selected rule.
- The bordered list pane dynamically fits small categories, caps large categories near two-thirds with scrolling, and gives all remaining space to the preview.
- Always, Never, Prefer, and Context retain distinct green, red, amber, and purple visual identities.
- Short terminals preserve minimum list and preview space and safely fall back to the full list when both panes cannot fit.

## 0.8.0

Tandem v0.8.0 gives every writable checkout and linked worktree a stable, isolated event-writer identity without configuration.

### Events and collaboration

- Tandem atomically creates and reuses an ignored `.tandem/actor-id` UUID for each independent checkout or linked worktree.
- New audit events remain tracked in separate `.tandem/events/<actor-id>.jsonl` ledgers, preserving existing per-actor sequence identities and legacy event reads without migration.
- Concurrent processes in one worktree converge on the same identity and retain serialized event appends, while independent clones and worktrees use distinct ledgers that merge normally through Git.
- Actor identity is non-configurable, so shell variables and orchestration integrations cannot accidentally collapse independent worktrees onto one event ledger.
- Git projects add the identity path to local exclude state without changing tracked project policy; non-Git workspaces retain the same local identity behavior.

### Integration boundaries

- Tandem alone owns actor identity generation, persistence, validation, and event writing.
- Herdr, Worktrunk, Pi Workers, Reviewers, Subagents, and Pi-Tandem remain identity-unaware; retained or recovered worktrees reuse their identity and new worktrees receive a new one.

## 0.7.2

Tandem v0.7.2 gives the bare `tandem` command a polished, concise landing page.

### CLI

- Commands are grouped by purpose with aligned names and short descriptions.
- The landing page includes every top-level command and points to `tandem <command> --help` for detailed usage.
- Restrained terminal styling is enabled only for interactive terminals; piped output and `NO_COLOR` remain ANSI-free.

## 0.7.1

Tandem v0.7.1 fixes protocol 0.2 upgrades for projects containing recognized legacy priority aliases.

### Fixed

- Explicit `tandem upgrade` canonicalizes legacy `med` and `normal` priorities to `medium` in active documents and completed logs while preserving unrelated frontmatter and Markdown bodies.
- Already-canonical priorities and archived log content remain unchanged; ordinary commands still never upgrade or mutate projects implicitly.

## 0.7.0

Tandem v0.7.0 establishes protocol 0.2 and a canonical implementation architecture shared by peer CLI and TUI interfaces.

### Architecture

- Repository protocol Markdown remains normative, with one executable Rust protocol layer owning documents, IDs, hierarchy, workflow, accords, reviews, events, and diagnostics.
- `project::TandemProject` now owns concrete `.tandem` discovery, preservation, locking, atomic writes, archives, and event files.
- Shared application operations coordinate protocol semantics and project I/O for both CLI and TUI mutations.
- The CLI and TUI are explicit peer interfaces; `main.rs` and `tui/mod.rs` are focused wiring roots, and cohesive TUI modules own Board projection, rendering, input, reload, validation, chrome, and text.

### Protocol compatibility

- New projects use protocol 0.2.0.
- Existing protocol 0.1.0 projects require an explicit `tandem upgrade`; ordinary commands never upgrade project data implicitly.
- Legacy custom task-like documents remain preserved as deprecated read-only content after upgrade.

### Validation

- Added compiled-command behavior coverage for protocol compatibility, project mutations, hierarchy, completion, logs, rules, and decisions.
- Strict Clippy, extension smoke tests, documentation builds and link checks, packaging checks, PTY tests, and direct TUI validation cover the refactored boundaries.

## 0.6.5

Tandem v0.6.5 makes Board workflow-state chips themeable, with a Verdigris preset tuned for clear work-state scanning.

### TUI and themes

- Theme files can declare reusable color aliases and assign distinct colors to any configured workflow-state chip.
- The Verdigris preset renders WIP in burnt copper and validation in heather purple, while TODO keeps its subdued neutral fallback.

## 0.6.4

Tandem v0.6.4 removes the retired `ready` accord action from active interfaces while preserving compatibility for existing records.

### Fixed

- Bare `tandem accord` and Pi-Tandem now advertise only supported accord actions.
- `tandem accord ready` reports the current supported actions instead of implying that it remains available.
- Existing persisted `accord.status: ready` values remain readable for compatibility.

## 0.6.3

Tandem v0.6.3 simplifies accord claims and adds explicit correction paths for decision records.

### Added

- New work starts with `tandem accord claim`; legacy `ready` records remain readable.
- Decisions can be updated or withdrawn through supported CLI commands with audit history.

## 0.6.2

Tandem v0.6.2 improves the Board hierarchy and its release-facing guidance.

### Fixed

- Board hierarchy presentation now follows the canonical Epic, Task, and Subtask relationships.
- Release documentation better distinguishes the supported CLI and Pi integration workflows.

## 0.6.1

Tandem v0.6.1 strengthens task cancellation and safe task-body editing.

### Added

- Task cancellation records a reasoned archived outcome while preserving project history.
- Task bodies can be edited through the supported CLI workflow.

## 0.6.0

Tandem v0.6.0 establishes the canonical Epic, Task, and Subtask hierarchy across the protocol, CLI, TUI, and Pi integration.

### Added

- Direct Epic Tasks use global task IDs, while only direct Task children use parent-derived Subtask IDs.
- CLI and TUI hierarchy displays validate and expose the canonical relationships consistently.
