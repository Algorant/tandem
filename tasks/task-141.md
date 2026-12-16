---
id: task-141
uid: 5ec9a166-430e-4b54-9336-4eb350929a06
type: task
title: "Release 0.24.1 restoring resolution on list rows"
state: in-progress
effort: "small"
assignee: "tandem"
tags: ["cli", "release"]
accord:
  status: "claimed"
  acceptance: ["tandem 0.24.1 is published with 061c657's change on main: list --json rows carry resolution for archived tasks and null otherwise, matching show.", "0.24.1 installed by mise up; the installed binary lists herdra's archived rows with resolution objects and herdra/bin/herdra tasks list runs without a too-old error.", "Herdra is told what else sits on correct-routing-evidence, private-board-routes and bulk-closure-details beyond main."]
  claimedAt: "2026-12-16T22:43:12Z"
  updatedAt: "2026-12-16T22:43:12Z"
createdAt: "2026-12-16T22:43:12Z"
updatedAt: "2026-12-16T22:43:12Z"
---

## Description


## Ask

Urgent regression reported by Herdra on herdra:task-522: 0.24.0 dropped `resolution` from `tandem list --json`, which the previously installed build (0.23.0+061c657) carried. Herdra window fails every board read with "its tandem is too old ... has no resolution", so Review and Done totals are unknown.

Cause: 061c657 "Expose resolution on list rows" only ever lived on correct-routing-evidence, private-board-routes and bulk-closure-details, never on main.

## Scope

Land that one change on main (survey the three branches and report anything else Herdra may rely on, without merging them wholesale), cut 0.24.1, install it, and confirm archived list rows carry `resolution` and herdra/bin/herdra tasks list runs without a too-old error.

