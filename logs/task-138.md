---
id: task-138
uid: a64ad5d9-9a97-41a1-8979-b76f43b0b39b
type: task
title: "tandem show --children: ordered children with state and last log line"
effort: "small"
assignee: "pi:show-children-flag"
references: ["herdra:task-518", "herdra:task-518-7"]
tags: ["cli"]
accord:
  status: "claimed"
  acceptance: ["tandem show <id> --children prints the unchanged header block, a Children: N line, and one ordered row per child with id, state, accord, last log line and title; a record with no children prints Children: 0 and exits 0.", "tandem show <id> --children --json prints one JSON object: parent id plus the existing child entries with an added lastLog object; no field removed from today's show --json output.", "Children are ordered exactly as show --json returns them today, and the last log line comes from the newest ledger event through the projection the TUI Logs timeline also uses.", "Usage errors exit 2 and a missing record exits 1, matching today's show; the existing show contract in tandem/tests/cli_behavior.rs still passes with a children case added there, and just dev-check passes."]
  claimedAt: "2026-12-16T22:16:07Z"
  updatedAt: "2026-12-16T22:22:31Z"
createdAt: "2026-12-16T22:15:01Z"
updatedAt: "2026-12-16T22:22:31Z"
archivedAt: "2026-12-16T22:22:31Z"
resolution:
  outcome: "completed"
  note: "Added `tandem show <id> --children` with an app-owned child/last-log projection shipped to both the CLI and the TUI Logs timeline, committed as 13ec44f.; merged 64b9a500245894b0c11c7d34b38d890ad5101729..13ec44f9871039d26087566df879d1acf4adeb5d; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit 64b9a500245894b0c11c7d34b38d890ad5101729..13ec44f9871039d26087566df879d1acf4adeb5d"
---
## Ask

Relayed from herdra:task-518-7 (approved CLI additions survey, Algorant): add `tandem show <id> --children`, listing a record's ordered children with state and last log line.

## Confirmed shape (Herdra, reversible)

1. Child order is exactly the order `show --json` already returns `children` — never a second ordering.
2. The last log line is the newest entry in the board's append-only event ledger for that id: `<ts> <event>` plus the event's own summary detail, omitting a detail that merely repeats the child title. One shared projection with the TUI Logs timeline, never a duplicate renderer.
3. `--children` adds a section under today's header block; the header itself is unchanged.

Flag and help (everything else in `show` unchanged):

```
Options:
  -j, --json
      --children  List this record's children with state and latest activity
  -h, --help      Print help
```

Human output is tab-separated like `tandem list` — id, state, accord status, last log line, title — with no padding, truncation or wrapping by Tandem. An archived child carries its resolution outcome (completed/canceled/failed) where `state` would be. A record with no children prints `Children: 0`.

```
ID: task-518
Type: task
Title: Find where a new or improved CLI would pay off
Location: board
State: in-progress
Accord: rework
Assignee: Herdra
Children: 7
task-518-1	todo	ready	2026-12-16T22:11:12Z task.created	hl: homelab CLI (cart-lab), design first
```

`--json` with `--children` prints one object on stdout: the parent id and the child rows, each row today's `show --json` child entry plus `lastLog: {ts, event, summary}` (`null` when the record has no event). No existing field changes.

Exit codes unchanged: 0 success (including zero children), 1 record not found or board error, 2 usage error. Warnings stay on stderr in text mode and in the JSON `warnings` array.

## Layers

`app` owns the projection (`children_with_log` and `last_log` over the existing `ReadSnapshot`), the CLI only renders it, and `tui/logs.rs` imports the same event-summary helper instead of keeping its own copy.