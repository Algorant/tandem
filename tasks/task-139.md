---
id: task-139
uid: a6e669f6-60bf-47e1-99ab-b38a2202a4d8
type: task
title: "Reject --children on a rule ID with a usage error"
state: in-progress
effort: "small"
assignee: "tandem"
tags: ["cli"]
accord:
  status: "claimed"
  acceptance: ["tandem show <rule-id> --children exits 2 with one clear stderr line naming the flag and the rule ID, in both text and --json form.", "tandem show <rule-id> without --children still prints the rule and exits 0, and just dev-check passes."]
  claimedAt: "2026-12-16T22:23:40Z"
  updatedAt: "2026-12-16T22:23:40Z"
createdAt: "2026-12-16T22:23:40Z"
updatedAt: "2026-12-16T22:23:40Z"
---

## Description


## Ask

Herdra, on tandem:task-138: `tandem show <rule-id> --children` quietly ignored the flag because `show` falls back to rule rendering. Make it a usage error with a clear message and exit 2.

## Scope

One guard in the CLI fallback path; no change to rule rendering itself and none to record children. Real-binary check on a scratch board plus the existing `show` case in `tandem/tests/cli_behavior.rs`.

