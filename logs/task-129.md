---
id: task-129
uid: d1d88d1f-d711-46de-8903-f4b9fa57ff4c
type: task
title: "Refuse closing an ask without a reviewer"
references: ["herdra:task-435", "herdra:task-435-1"]
tags: ["protocol"]
accord:
  status: "claimed"
  claimedAt: "2026-12-11T20:05:38Z"
  updatedAt: "2026-12-11T20:07:36Z"
createdAt: "2026-12-11T20:05:29Z"
updatedAt: "2026-12-11T20:07:36Z"
assignee: "pi:ask-needs-reviewer"
archivedAt: "2026-12-11T20:07:36Z"
resolution:
  outcome: "completed"
  note: "complete and cancel now refuse a task tagged `ask` without a nonblank --reviewer (exact message, checked under the lock before any write); cancel gained --reviewer stored as resolution.reviewer; answer passes its actor for both accept and decline. One commit 0770499; no release, install or push (held).; merged 9b264dc7ea1c1106989a38020e70b7f71a61dc29..07704998bd0f29767d6772f62b5adb30bce9f117; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit 9b264dc7ea1c1106989a38020e70b7f71a61dc29..07704998bd0f29767d6772f62b5adb30bce9f117"
---

## Description


## Description

Execution task for herdra:task-435, stage herdra:task-435-1. Algorant approved the task lifecycle plan, version A: an ask closes only by his answer.

## Change

- `tandem complete` and `tandem cancel` refuse a task tagged `ask` unless `--reviewer <name>` is given, with the error: "an ask closes only by Algorant's answer: deliver it instead (tandem accord deliver)".
- Add `--reviewer` to `cancel`, stored in `resolution.reviewer` like complete.
- Nothing else changes: untagged tasks and subtasks close as today, and `tandem answer --action accept` keeps working (it records a reviewer).
- Pointer: `complete_with_lock` in tandem/src/app/tasks.rs and the cancel path.

## Verify (scratch board)

Ask complete without reviewer refused; with `--reviewer Algorant` succeeds; `cancel --reviewer` stored; untagged unaffected.

## Hold

Build and test now; HOLD release and install until the coordinator says the .pi stage is live (otherwise worker_finish and task_move hit the refusal mid-merge). Evidence to the Task lifecycle design manus (t5q1), Herdra in copy.

