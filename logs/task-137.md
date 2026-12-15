---
id: task-137
uid: aec5604f-da2e-40ca-89ba-026b076a902b
type: task
kind: "research"
title: "Plan a safe Tandem release that keeps Herdra's closure fields"
references: ["herdra:task-434", "herdra:task-434-11", "task-97", "task-133", "task-134", "task-135"]
tags: ["config"]
accord:
  status: "claimed"
  claimedAt: "2026-12-15T19:52:24Z"
  updatedAt: "2026-12-15T19:54:38Z"
createdAt: "2026-12-15T19:52:12Z"
updatedAt: "2026-12-15T19:54:38Z"
assignee: "pi:closure-fields-release-plan"
archivedAt: "2026-12-15T19:54:38Z"
resolution:
  outcome: "completed"
  note: "Manus Closure fields release plan [task-137] finished by its starter on the shared checkout /home/algorant/Projects/tandem; no merge, and no commit range is attributed to it."
---

## Description


## Description

Proposal only (no build, merge, test, install, publish or product edit) for herdra:task-434, stage herdra:task-434-11. Algorant asked for a plan in Tandem.

Questions:
- What is broken in Herdra today versus what would regress if current Tandem main were installed.
- What the closure fields are (the `resolution` object on list rows from task-134 / 061c657), what list rows would lose on main or a 0.23.0 reinstall and why, with a paired concrete example.
- Minimal local candidate contents versus unrelated changes (task-133 test cutover, task-97 TD-05, task-135 TD-08).
- Isolated verification and rollback.
- What would remain unfixed (automatic Pending, wrong owner and similar), pointing to the separate task-136 track.

Reference: http://desktop.tail1cefc.ts.net:8228/p/3ZRUi9gVFnQ. Deliverable: one dedicated plain-language Sideshow proposal with thumbnails and a precise recommended decision. All agents on Opus Low.

