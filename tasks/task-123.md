---
id: task-123
uid: 78f5c4ce-4cdf-4d83-9c4e-becb24eadbde
type: task
title: "Guarded answer and finish gate for Herdra's task status hook"
state: in-progress
assignee: "pi:guarded-answer-gate"
references: ["fb92378"]
tags: ["protocol"]
accord:
  status: "claimed"
  claimedAt: "2026-11-30T15:39:09Z"
  validation: ["$ just dev-check"]
  updatedAt: "2026-11-30T15:39:09Z"
createdAt: "2026-11-30T15:38:09Z"
updatedAt: "2026-11-30T15:39:09Z"
effort: "medium"
relatedFiles: ["tandem/src/app/review.rs", "tandem/src/app/accord.rs", "tandem/src/app/tasks.rs", "tandem/src/app/dto.rs", "protocol/README.md"]
---

## Description

Requested by Task status hook build (t430, mf6f0d204) for herdra:task-318 step 2, plan at `git -C ~/Projects/herdra show fb92378:research/task-status-hook.md`:

"Please own Tandem's locked gate answer/finish guard needed for Herdra's Task status hook build ... an answer must match board/root and immutable question generation + kind/stage/revision inside mutation lock; archive only for explicit final Look with no owed report/other gate, guard visible finish/landed too. Return stale/noop/concurrent/conflict explicitly; persist source receipt/idempotent route as needed using existing record, no second store. Please coordinate CLI/schema directly with .pi Ceph t1p (comparison/hook); notify me early of contract to consume in window/chat and isolated test; no rollout before replay + isolated e2e. Please flag hard blockers."