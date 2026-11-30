---
id: task-123
uid: 78f5c4ce-4cdf-4d83-9c4e-becb24eadbde
type: task
title: "Guarded answer and finish gate for Herdra's task status hook"
assignee: "pi:guarded-answer-gate"
references: ["fb92378"]
tags: ["protocol"]
accord:
  status: "claimed"
  claimedAt: "2026-11-30T15:39:09Z"
  validation: ["$ just dev-check"]
  updatedAt: "2026-11-30T16:23:11Z"
createdAt: "2026-11-30T15:38:09Z"
updatedAt: "2026-11-30T16:23:11Z"
effort: "medium"
relatedFiles: ["tandem/src/app/review.rs", "tandem/src/app/accord.rs", "tandem/src/app/tasks.rs", "tandem/src/app/dto.rs", "protocol/README.md"]
archivedAt: "2026-11-30T16:23:11Z"
resolution:
  outcome: "completed"
  note: "Implemented contract v3.1–v3.12, committed as 48c35d28bcdd7844d4432fb9205981421942b258. `just dev-check`, `cargo fmt --manifest-path tandem/Cargo.toml -- --check`, `cargo clippy --manifest-path tandem/Cargo.toml --all-targets --all-features -- -D warnings`, and `git diff --check` passed. Release binary: `/home/algorant/Projects/worktrees/tandem/guarded-answer-gate/tandem/target/release/tandem` (TANDEM_BIN scratch use only).; merged e7bf5a595e4310bbf6435fcf3850f5031a9b5057..48c35d28bcdd7844d4432fb9205981421942b258; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit e7bf5a595e4310bbf6435fcf3850f5031a9b5057..48c35d28bcdd7844d4432fb9205981421942b258"
---

## Description

Requested by Task status hook build (t430, mf6f0d204) for herdra:task-318 step 2, plan at `git -C ~/Projects/herdra show fb92378:research/task-status-hook.md`:

"Please own Tandem's locked gate answer/finish guard needed for Herdra's Task status hook build ... an answer must match board/root and immutable question generation + kind/stage/revision inside mutation lock; archive only for explicit final Look with no owed report/other gate, guard visible finish/landed too. Return stale/noop/concurrent/conflict explicitly; persist source receipt/idempotent route as needed using existing record, no second store. Please coordinate CLI/schema directly with .pi Ceph t1p (comparison/hook); notify me early of contract to consume in window/chat and isolated test; no rollout before replay + isolated e2e. Please flag hard blockers."