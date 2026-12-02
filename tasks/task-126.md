---
id: task-126
uid: 918af66b-08bd-4adc-b298-1af7806bf62c
type: task
title: "Guard answers against the current Review question"
state: "in-progress"
tags: ["ask"]
accord:
  status: "claimed"
  claimedAt: "2026-12-02T01:39:17Z"
  updatedAt: "2026-12-02T02:07:32Z"
createdAt: "2026-12-02T01:38:39Z"
updatedAt: "2026-12-02T02:07:32Z"
assignee: "pi:guard-review-answers"
---

## Description

Dependency of Algorant’s approved narrow Herdra orchestration MVP (herdra:task-367); no live rollout. Tandem 0.20 currently offers unconditional rework/complete. Expose a fresh opaque question identity for each Review in list/show and a JSON answer mutation for the exact root + question identity + action/note. Under the same board lock as the write, reject missing, stale, and repeated question identities without mutating; never trust show-before-write. Save the decision/outcome and return the changed record including owner (for a one-row update). Cover reply/feedback → Working, decline → closed not applied, accept a Look → completed, with no broad lifecycle work. Coordinate exact CLI/JSON contract with Herdra before fixing the interface; prove the previous same-shaped stale-Yes defect closed using real isolated CLI. No live upgrade/rollout or separate poller.
