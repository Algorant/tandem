---
id: task-132
uid: 549ae43b-53f7-4d88-b00b-5522598a255d
type: task
title: "Add references to list rows"
state: "in-progress"
references: [".pi:task-935", ".pi:task-935-1"]
tags: ["protocol"]
accord:
  status: "claimed"
  claimedAt: "2026-12-12T06:09:12Z"
  updatedAt: "2026-12-12T06:09:12Z"
createdAt: "2026-12-12T06:09:05Z"
updatedAt: "2026-12-12T06:09:12Z"
assignee: "pi:list-references-field"
---

## Description


## Description

Execution task for .pi:task-935, stage .pi:task-935-1: unblock Herdra's approved linked-task reader, which reads `tandem list --scope all --json` and needs each row's stored references.

## Change

Additive only: `list --json` rows gain `references` (array of strings, `[]` when none), filled with the same `values(document, "references")` the `show` projection uses (tandem/src/app/dto.rs). One docs line in docs/cli/index.md. No other changes.

## Constraints

Local candidate only: no publication, install, tag, version bump or live change. No interaction with the audit unit-test cutover (task-131).

## Verify

Real scratch board: list `references` for a root task, a subtask, an archived task and a task with none (`[]`), each equal to `show`'s `references`.

