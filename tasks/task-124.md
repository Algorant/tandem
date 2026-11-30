---
id: task-124
uid: 60a83ee7-0ff5-4040-a454-a6227f2aa6eb
type: task
title: "Acknowledge completed reports"
state: in-progress
effort: "small"
assignee: "pi:acknowledge-completed-reports"
tags: ["protocol", "ask"]
accord:
  status: "claimed"
  claimedAt: "2026-11-30T16:17:15Z"
  updatedAt: "2026-11-30T16:28:29Z"
createdAt: "2026-11-30T16:17:00Z"
updatedAt: "2026-11-30T16:28:29Z"
---

## Description

Requested by Research shelf action mockups (t44q, m73ccf79b) for the Herdra shelf build, approved by Algorant:
"Can Tandem add a synced, idempotent acknowledgment timestamp for completed reports without changing their archive resolution? ... `tandem acknowledge <id> --json` accepts only a completed archived task on the current board, records the first acknowledgment time (UTC RFC3339), leaves tags, archive timestamp, original resolution and body untouched ... Repeating returns the same timestamp, including after restart/sync; ordinary active/missing/canceled tasks fail clearly. Expose nullable `acknowledgedAt` on archived entries in `tandem list --json --scope all` and `tandem show <id> --json`."

Design: an event `task.acknowledged`, not a rewrite of the archived file, so Logs stay immutable. acknowledgedAt is derived as the earliest such event for the id across all actor logs; it is stable after a concurrent ack on two machines syncs.
