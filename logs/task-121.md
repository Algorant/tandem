---
id: task-121
uid: 8f481cb7-cd30-409f-842c-4607b7df746d
type: task
title: "Fast path and one-list support for the Herdra framework"
tags: ["protocol", "ask"]
accord:
  status: "accepted"
  acceptance: ["Herdra approves Tandem's plan for the framework reset", "The approved changes land in one revertible release and the real check passes"]
  claimedAt: "2026-11-30T03:10:50Z"
  deliveredAt: "2026-11-30T03:20:11Z"
  validation: ["$ just dev-check"]
  summary: "Implemented the approved fast path, optional acceptance, optional review criterion, validation rework, and list fields in commit 685be30cf88209610ad9054aa81ed94c4041409a."
  evidence: ["`--claim` creates claimed work in one operation and records an attempt event: The app writes task state `in-progress`, top-level assignee and Accord status `claimed`, plus the `accord.claimed` event. The release-binary e2e verified state/status/assignee and no acceptance.", "Acceptance criteria are optional across Task kinds and updates: Removed the kind-specific acceptance rule and `acceptance_is_optional`; updated existing unit/integration assertions. `just dev-check` passed, and the e2e confirmed a standard task is added without acceptance.", "Review criterion is optional but validated when supplied: `review --note` entered validation with no `validation.criterion`; list JSON contained `question: A or B?`. Existing exact-match rejection remains covered by integration tests.", "CLI accord rework on validation uses shared Validation behavior: The CLI path routes to `request_validation_rework`, setting `in-progress`, clearing validation metadata, and appending feedback under `## Feedback`. The exact claimed→review→rework e2e passed.", "List JSON includes the four new nullable projections: Observed `blockedNote: waiting`, `question: A or B?`, and archived `archivedAt` plus `outcome: completed`; absent fields were serialized as null.", "Protocol/docs and requested change boundaries: Updated protocol and CLI/concepts documentation while keeping protocol 0.5.0. No release metadata, tags, or `.tandem/` files were changed; all work is in the single commit above."]
  filesChanged: ["docs/cli/index.md", "docs/concepts/index.md", "protocol/README.md", "tandem/src/app/accord.rs", "tandem/src/app/dto.rs", "tandem/src/app/review.rs", "tandem/src/app/tasks.rs", "tandem/src/cli/commands.rs", "tandem/src/cli/model.rs", "tandem/src/protocol/accord.rs", "tandem/src/protocol/document.rs", "tandem/src/tui/board/mod.rs", "tandem/tests/kind_behavior.rs", "tandem/tests/review_behavior.rs"]
  updatedAt: "2026-11-30T03:20:26Z"
createdAt: "2026-11-30T02:49:38Z"
updatedAt: "2026-11-30T03:20:26Z"
assignee: "tandem-fast-path"
effort: "medium"
relatedFiles: ["tandem/src/app/tasks.rs", "tandem/src/app/accord.rs", "tandem/src/app/review.rs", "tandem/src/app/dto.rs", "tandem/src/protocol/document.rs", "tandem/src/protocol/accord.rs", "protocol/README.md", "docs/"]
archivedAt: "2026-11-30T03:20:26Z"
resolution:
  outcome: "completed"
  note: "Merged by worker_finish: tandem-fast-path → main at 685be30cf88209610ad9054aa81ed94c4041409a."
---

## Description

Algorant, 2026-11-29 (relayed verbatim by Herdra, m6d946fba):\n- "I want one simple framework for you, herdra, to be able to simply, elegantly, empirically, and straightforwardly go through a simple task list. I want to only talk to you. ... I need all of these to be simple, straightforward, and build on each other in the linux/unix philisophy of being able to do one hting and do it well, and not step on each others toes or mix responsibilities."\n- "if anything we can create a 'fast path' in tandem itself where very quick, unordered, fast/simple tasks can be created while an agent can begin working on it (whether thats mockups or a sideshow rport or an analysis etc) while the task is created, then an agent cna fill in the blanks in parallel or as the information is found to fill in the blnaks in the task. just a thought. the problem with deferring to 'no don't always need a task' is that we end up with a problem of having to triage or categorize tasks before they even start, and that requires either herdra making a determination or asking me, which is against the spirit of an orchestrator."\n- Decided: every ask becomes a Tandem task the moment it arrives, details filled in as the work goes; the Herdra list and Herdra window become a cross-project view of Tandem, replacing bin/herdra-open and its ledger.\n\nPlan source: ~/Projects/herdra/FRAMEWORK.md (Layer 2). Plan first; build only after Herdra approves.
