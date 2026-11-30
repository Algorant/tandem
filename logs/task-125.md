---
id: task-125
uid: d95568d5-8cd1-4198-b96b-1ee7797027a0
type: task
title: "Verify the Tandem rollback"
tags: ["ask"]
accord:
  status: "accepted"
  claimedAt: "2026-11-30T16:41:08Z"
  deliveredAt: "2026-11-30T16:41:17Z"
  summary: "Both changes out of active source, scratch and verified machines: local main reset to released e7bf5a5 (unpublished 48c35d2 preserved), scratch empty, desktop and archbox on 0.20.0 without the guard or acknowledgment."
  evidence: ["git status -sb on ~/Projects/tandem: main...origin/main with 0 ahead, 0 behind; HEAD e7bf5a5 'Prepare tandem 0.20.0', the exact released source; working tree clean.", "Before the reset, 48c35d2 was ahead 1 of origin/main and on no remote branch (git branch -r --contains 48c35d2 empty), so removing it rewrote no published history.", "Preserved outside the active path before removal: tag preserved/task-123-guard (48c35d2), ~/.local/state/tandem/task-123-guard.bundle (git bundle verify: records a complete history), and 0001-Add-guarded-validation-answers-and-finish-gates.patch; the acknowledgment attempt keeps tag preserved/task-124-acknowledge (1cfc690) with its bundle and patch.", "git grep at HEAD over tandem/src, docs and protocol: fn answer( 0, --gate 0, intakeKey 0, expect-rev 0, 'hold: start' 0, acknowledg 0; the only withdraw matches are the pre-existing Decision withdrawal in decisions.rs.", "Scratch: ~/.cache/tandem-scratch is now empty (the disposable guard candidate tandem-48c35d2-gate removed once its source was recoverable).", "Installed: desktop tandem 0.20.0 with answer absent, acknowledge absent, review --gate absent, add --hold absent. archbox tandem 0.20.0 with the same four absences. x1nano offline (ssh no route to host; tailscale last seen 16m ago) so unverified, still on the pre-guard 0.20.0 and tracked by needs-x1nano task-122.", "No new fix, test, release or installation was made; task-123 archived and untouched, task-124 canceled."]
  reviewer: "Algorant"
  updatedAt: "2026-11-30T16:41:23Z"
createdAt: "2026-11-30T16:40:15Z"
updatedAt: "2026-11-30T16:41:23Z"
assignee: "tandem-ceph"
archivedAt: "2026-11-30T16:41:23Z"
resolution:
  outcome: "completed"
  note: "Rollback verified by the tandem Ceph at Algorant's request: active source is the exact released e7bf5a5, both changes recoverable outside the active path, scratch empty, desktop and archbox verified clean at 0.20.0, x1nano offline and unverified."
  reviewer: "Algorant"
---

## Description

Algorant: "I reviewed the tandem changes. verify with me that they are completely discarded after we are done." This follows the write-up on acknowledgment and guarded answer/finish. Verify both absent from active Tandem source, release/installed binaries and scratch use; retain recoverable backups outside the active path. The acknowledgment is already canceled, the guard is paused and still an unpublished local main commit. No work on Herdra or Pi in this task.
