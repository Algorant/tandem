---
id: task-124
uid: 60a83ee7-0ff5-4040-a454-a6227f2aa6eb
type: task
title: "Acknowledge completed reports"
effort: "small"
assignee: "pi:acknowledge-completed-reports"
tags: ["protocol"]
accord:
  status: "claimed"
  claimedAt: "2026-11-30T16:17:15Z"
  updatedAt: "2026-11-30T16:28:29Z"
createdAt: "2026-11-30T16:17:00Z"
updatedAt: "2026-11-30T16:32:30Z"
archivedAt: "2026-11-30T16:32:30Z"
resolution:
  outcome: "canceled"
  note: "Algorant ordered immediate rollback of the Acknowledge completed reports work (task-124) only; the guarded answer/finish change is separate and stays. The unmerged attempt is preserved before removal: tag preserved/task-124-acknowledge (1cfc690), plus a bundle and patch at ~/.local/state/tandem/. Nothing was merged into main, released or installed."
---

## Description

A dependency of the Herdra shelf build, requested by Herdra through the shelf builder (Research shelf action mockups, t44q, m73ccf79b). This is not a separate user ask: it exists so the shelf can mark a completed report as read.

What Algorant approved is the shelf's button workflow (mark a report acknowledged). Cross-machine storage of that state was my implementation choice, not part of what he approved; it is described below so it can be reviewed on its own.

The question it answers:
"Can Tandem add a synced, idempotent acknowledgment timestamp for completed reports without changing their archive resolution? ... `tandem acknowledge <id> --json` accepts only a completed archived task on the current board, records the first acknowledgment time (UTC RFC3339), leaves tags, archive timestamp, original resolution and body untouched ... Repeating returns the same timestamp, including after restart/sync; ordinary active/missing/canceled tasks fail clearly. Expose nullable `acknowledgedAt` on archived entries in `tandem list --json --scope all` and `tandem show <id> --json`."

Design: an event `task.acknowledged`, not a rewrite of the archived file, so Logs stay immutable. acknowledgedAt is derived as the earliest such event for the id across all actor logs; it is stable after a concurrent ack on two machines syncs.