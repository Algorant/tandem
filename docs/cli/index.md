---
title: CLI
description: Compact reference for tandem commands and global options.
---

The `tandem` command finds the nearest workspace from the current directory. Run `tandem --help` or `tandem <command> --help` for the authoritative syntax.

| Command | Use |
| --- | --- |
| `init [--title TITLE]` | Create a board with six enabled starter rules; report rules and existing agent-file pointers. |
| `add task TITLE [--acceptance TEXT] [--claim NAME]` | Create a Task; repeat optional `--acceptance` for criteria. `--claim` creates it directly in-progress and claimed. |
| `add decision TITLE` | Record a durable decision. |
| `show ID [--children]` · `assignment ID` | Read a record or a Task's delegation details; `--children` lists this record's children with state and latest activity. |
| `list [--no-sync]` · `search QUERY` | Find Board items; use `--scope archived` for Logs. Reads never sync; `--no-sync` is accepted for compatibility, has no effect, and prints one warning. |
| `update ID` | Change supported metadata or a record body. Does not change Task state or Accord status. |
| `accord claim ID --assignee NAME` | Claim work. |
| `accord deliver ID --summary TEXT --evidence TEXT` | Record the result and evidence. Repeat `--evidence` as needed. |
| `accord rework ID --note TEXT` · `accord block ID --note TEXT` · `accord resume ID` · `accord release ID --note TEXT` · `accord fail ID --note TEXT` | Manage an Accord. |
| `review ID --note TEXT [--criterion TEXT] [--kind look]` | Request human validation; an optional criterion must match an acceptance criterion. Each Review gets a fresh question identity. |
| `answer ID --question QID --action reply|decline|accept --note TEXT --json` | Answer the exact current Review under the board lock; reply returns to Working, decline archives canceled/not applied, and accept is Look-only. Success data is the changed list row with a durable `lastAnswer` receipt. |
| `complete ID [--reviewer NAME]` · `complete ID --summary TEXT --evidence TEXT... [--file-changed PATH...]` · `cancel ID --note TEXT [--reviewer NAME]` | Accept delivered work into Logs or cancel a Task. With `--summary` and at least one `--evidence` (both required together), a claimed or rework Task is delivered and accepted in one write and one sync, with no separate `accord deliver`. A Task tagged `ask` is refused unless `--reviewer` is given: an ask closes only by Algorant's answer, so deliver it instead (`tandem accord deliver`). |
| `link add\|remove ID TYPE TARGET` | Manage typed Task links. |
| `sync` · `sync status` · `sync resolve ID --keep local\|remote\|edited` | Synchronize and inspect or resolve board changes. |
| `migrate [--dry-run]` | Convert a supported older board to the current protocol. |
| `rules list [CATEGORY] [--all]` | Read enabled guidance; `--all` also shows disabled rules. |
| `rules add\|edit\|delete` · `rules enable ID` · `rules disable ID` | Manage rules; changing state preserves the same record. |
| `tui [--add-workspace PATH ...]` | Open the TUI; repeat `--add-workspace` to seed more local boards for this invocation. |

Global flags: `-j, --json` for JSON, `-h, --help` for help, and `-V, --version` for the installed binary version. There are no other short flags.

Rules list JSON keeps `data` as an array of `{id, category, rule, source, enabled}` items. State changes return `{id, enabled, changed, sync}` within `data`; repeating the same state returns `changed: false` without changing the file, timestamp or event ledger. No disable confirmation is required. Ordinary rule edits preserve enabled state and unrelated metadata.

Fresh init JSON also reports `rules` with final published identities and `pointers` with per-file `added`, `already-present`, `absent` or `same-target` status. Only existing root `AGENTS.md` / `CLAUDE.md` are updated, in place with bytes and mode preserved. A directory/non-regular target is an error; a missing symlink target is skipped. A late failure reports partial initialization instead of rolling it back. An existing board still makes init fail.

**Compatibility:** keep every machine and agent sharing a board on the same installed Tandem release and restart older processes after upgrading. Older clients ignore disabled rules and skip the data-only audit events, so timelines from a mixed set can be incomplete. No board migration or event-file edits are needed.

A Task validation beginning with `$ ` is a runnable command; unprefixed text is a manual check. For example, `--validation '$ just dev-check'` records a command to run, while `--validation 'Review the rendered page'` records a manual check.

With `--json`, commands return an envelope such as:

```json
{"ok":true,"data":{},"warnings":[]}
```

`show --children --json` keeps the same detail object and adds `lastLog: {ts, event, summary}` to each child entry; `summary` is `null` when the newest event carries no detail or only repeats the child title. `--children` adds a `Children: N` line and one tab-separated row per child (id, state, accord, last log line, title) to human output, in the same order as the JSON children.

`list --json` items carry `id`, `type`, `kind`, `title`, `location`, `state`, `priority`, `effort`, `assignee`, `parentId`, `tags`, `references`, `accordStatus`, `blockedNote`, `question`, `archivedAt`, `outcome`, `resolution` and `updatedAt`. `resolution` is the same object as `show`'s `data.resolution` (`{outcome, note, filesChanged, reviewer}`, with `note` and `reviewer` `null` when unrecorded) for an archived task, and `null` for active records and decisions; it is read from the already-loaded row with no per-row lookup. `references` is always an array, `[]` when none, matching `show`. The four new fields are `null` when absent; `blockedNote` is populated only for a blocked Accord. `--no-sync` is accepted and ignored: reads never sync or fetch, so the flag changes nothing and the command prints one warning saying so.

Reads and writes never run Git sync work. A mutation saves the board files, and `tandem sync` is the one command that commits, fetches and pushes them; a command that creates a record (`init`, `add`, `rules add`) publishes it so its ID is final. Until then a mutation reports `pending`.

JSON errors instead return `ok: false` and an `error` object (no `data` or `warnings`): `{"ok":false,"error":{"code":"...","message":"...","details":{}}}`. Human-readable output is the default. For a Task workflow, see the [Quickstart](/quick-start/).
