---
id: task-131
uid: 2c889c4a-94aa-463b-80de-a11ffea8f8e8
type: task
kind: "research"
title: "Map what protects a Tandem release before the unit-test cutover"
state: todo
references: ["herdra:task-434", "herdra:task-434-2"]
tags: ["config"]
accord:
  status: "ready"
  updatedAt: "2026-12-12T06:07:23Z"
createdAt: "2026-12-12T06:07:23Z"
updatedAt: "2026-12-12T06:07:23Z"
---

## Description


## Description

Read-only prep for audit finding TD-02 (approved in principle: remove the in-source unit tests). Execution task for herdra:task-434, stage herdra:task-434-2. Algorant chose to prepare release checks separately before any test removal. No removals in this task.

## Questions

- What `just release` (justfile cargo test --release) and `just dev-check` run.
- Which checks still protect a release if the ~320 in-source unit tests go.
- Confirm the 11 files under tandem/tests/ run through the real binary and stay.
- AGENTS.md guidance (around lines 174 and 214) that conflicts with the cutover.
- The smallest safe cutover plan: TD-02, then TD-04 (dead-code allows).

Evidence reported to the Audit checklist responses manus (t5w4).

