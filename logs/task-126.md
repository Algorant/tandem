---
id: task-126
uid: 918af66b-08bd-4adc-b298-1af7806bf62c
type: task
title: "Guard answers against the current Review question"
tags: ["ask"]
accord:
  status: "claimed"
  claimedAt: "2026-12-02T01:39:17Z"
  updatedAt: "2026-12-02T02:10:00Z"
createdAt: "2026-12-02T01:38:39Z"
updatedAt: "2026-12-02T02:10:00Z"
assignee: "pi:guard-review-answers"
archivedAt: "2026-12-02T02:10:00Z"
resolution:
  outcome: "completed"
  note: "Committed the focused projection fix as 4d11355: answer success now builds its canonical list-item DTO from the persisted Task/Log document while the existing board lock is held, before sync. The uninstalled release binary is `/home/algorant/Projects/worktrees/tandem/guard-review-answers/tandem/target/release/tandem`.; merged e7bf5a595e4310bbf6435fcf3850f5031a9b5057..117e0bf878e500b5a2f9441bcf3b02239ad33f1b; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit e7bf5a595e4310bbf6435fcf3850f5031a9b5057..117e0bf878e500b5a2f9441bcf3b02239ad33f1b"
---

## Description

Dependency of Algorant’s approved narrow Herdra orchestration MVP (herdra:task-367); no live rollout. Tandem 0.20 currently offers unconditional rework/complete. Expose a fresh opaque question identity for each Review in list/show and a JSON answer mutation for the exact root + question identity + action/note. Under the same board lock as the write, reject missing, stale, and repeated question identities without mutating; never trust show-before-write. Save the decision/outcome and return the changed record including owner (for a one-row update). Cover reply/feedback → Working, decline → closed not applied, accept a Look → completed, with no broad lifecycle work. Coordinate exact CLI/JSON contract with Herdra before fixing the interface; prove the previous same-shaped stale-Yes defect closed using real isolated CLI. No live upgrade/rollout or separate poller.
