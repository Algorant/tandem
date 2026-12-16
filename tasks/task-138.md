---
id: task-138
uid: a64ad5d9-9a97-41a1-8979-b76f43b0b39b
type: task
title: "tandem show --children: ordered children with state and last log line"
state: in-progress
effort: "small"
assignee: "tandem"
references: ["herdra:task-518", "herdra:task-518-7"]
tags: ["cli"]
accord:
  status: "blocked"
  acceptance: ["tandem show <id> --children prints the existing header block, a Children: N line, and one ordered row per child with id, state, accord, last log line and title; a record with no children prints Children: 0 and exits 0.", "tandem show <id> --children --json prints only JSON on stdout: the child rows with their last log entry, and no field removed from today's show --json output.", "Usage errors exit 2 and a missing record exits 1, matching today's show.", "A real-binary e2e in tandem/tests covers both modes and just dev-check passes."]
  claimedAt: "2026-12-16T22:15:01Z"
  note: "Command shape proposed to Herdra; building waits on its confirmation of order, last-log source and whether the children section replaces the header."
  updatedAt: "2026-12-16T22:15:15Z"
createdAt: "2026-12-16T22:15:01Z"
updatedAt: "2026-12-16T22:15:15Z"
---

## Description


## Ask

Relayed from herdra:task-518-7 (approved CLI additions survey, Algorant): add `tandem show <id> --children`, listing a record's ordered children with state and last log line.

## Scope

- One flag on the existing `show` verb; no new command, no schema change.
- Human output adds an ordered children section; today's header block stays as it is.
- `--json` keeps every existing field and gains the children projection only when `--children` is passed.
- The last log line is derived from the existing per-actor event ledger through one shared projection (the one the TUI Logs timeline already renders), never a second rendering.

## Process

Propose the exact command shape (help text, flags, human output, JSON, exit codes) to Herdra as a request before writing code; build only after that shape is confirmed.

