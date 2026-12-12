---
id: task-132
uid: 549ae43b-53f7-4d88-b00b-5522598a255d
type: task
title: "Add references to list rows"
references: [".pi:task-935", ".pi:task-935-1"]
tags: ["protocol"]
accord:
  status: "claimed"
  claimedAt: "2026-12-12T06:09:12Z"
  updatedAt: "2026-12-12T06:11:02Z"
createdAt: "2026-12-12T06:09:05Z"
updatedAt: "2026-12-12T06:11:02Z"
assignee: "pi:list-references-field"
archivedAt: "2026-12-12T06:11:02Z"
resolution:
  outcome: "completed"
  note: "`list --json` rows now carry `references` (always an array, `[]` when none), filled by the same `values(document, \"references\")` as show. docs/cli/index.md names the field. One commit, 6016905. Release binary: /home/algorant/Projects/worktrees/tandem/list-references-field/tandem/target/release/tandem; merged 78f7dddbe8562fc68228827387591477b052b33f..6016905b5337e80f8d91c5450211bfd29f8a6425; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit 78f7dddbe8562fc68228827387591477b052b33f..6016905b5337e80f8d91c5450211bfd29f8a6425"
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

