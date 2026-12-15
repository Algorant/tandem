---
id: task-136
uid: 0f53dd42-c8f4-40ee-82df-5354151f8072
type: task
title: "Explore task-state and routing fixes"
references: ["http://desktop.tail1cefc.ts.net:8228/p/rCbGmq5ekg0", "http://desktop.tail1cefc.ts.net:8228/p/jh0CXmoV8aY"]
tags: ["ask", "herdra-self", "herdra-report-rCbGmq5ekg0", "herdra-report-jh0CXmoV8aY"]
accord:
  status: "accepted"
  claimedAt: "2026-12-15T19:25:00Z"
  deliveredAt: "2026-12-15T19:30:49Z"
  summary: "Manus Task-state routing design [task-136] finished by its starter on the shared checkout /home/algorant/Projects/tandem; no merge, and no commit range is attributed to it."
  evidence: ["Manus Task-state routing design [task-136] finished by its starter on the shared checkout /home/algorant/Projects/tandem; no merge, and no commit range is attributed to it."]
  reviewer: "cli"
  updatedAt: "2026-12-15T19:31:56Z"
createdAt: "2026-12-15T17:44:48Z"
updatedAt: "2026-12-15T19:31:56Z"
assignee: "pi:task-state-routing-design"
lastAnswer.action: "accept"
lastAnswer.assignee: "pi:task-state-routing-design"
lastAnswer.note: "Herdra saved v1 {\"questionId\":\"92faed02-5f70-4486-8b97-0a18d15c2f5f\",\"kind\":\"look\",\"question\":\"Does this design explain the task status errors and what to fix first?\\nhttp://desktop.tail1cefc.ts.net:8228/p/jh0CXmoV8aY\\nChecked: Reviewed six before/after pairs and the reader’s wait logic. The Playoffs owner mismatch is confirmed; the background job explanation is still provisional.\\n\\n## Summary\\nThe first priority is to let the verified new owner clear an old wait without touching your holds. Then correct who may report status and stop labelling queued answers as blocked. This accepts the design only, not implementation.\\n\\n## Findings\\nThe report distinguishes a busy recipient from a missing one, partial work from completed delivery, and temporary jobs from idle shells. It proposes changes in Herdra, Pi and possibly Herdr. No change to Tandem itself is proposed.\",\"reviewer\":\"Algorant\",\"action\":\"accept\",\"note\":\"Yes\",\"feedback\":\"Yes this explains things, but I need to start a brand new task exploring why sideshow reports and herdra reports are ignoring the lookbook guidance and basically ONLY doing mermaid diagrams. separate investigation, report, propsal, and fixes.\",\"binding\":{\"task\":\"tandem:task-136\",\"owner\":\"Herdra\",\"assignee\":\"pi:task-state-routing-design\",\"from\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"to\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"target\":\"t6hb\",\"mode\":\"window\",\"journal\":{\"message\":\"ma56b8bda\"}}}"
lastAnswer.questionId: "92faed02-5f70-4486-8b97-0a18d15c2f5f"
validation.note: "Herdra review v1 99db95e7-7f84-40d3-9c86-af3cab7592c3 look\nDoes this design explain the task status errors and what to fix first?\nhttp://desktop.tail1cefc.ts.net:8228/p/jh0CXmoV8aY\nChecked: Reviewed six before/after pairs and the reader’s wait logic. The Playoffs owner mismatch is confirmed; the background job explanation is still provisional.\n\n## Summary\nThe first priority is to let the verified new owner clear an old wait without touching your holds. Then correct who may report status and stop labelling queued answers as blocked. This accepts the design only, not implementation.\n\n## Findings\nThe report distinguishes a busy recipient from a missing one, partial work from completed delivery, and temporary jobs from idle shells. It proposes changes in Herdra, Pi and possibly Herdr. No change to Tandem itself is proposed."
validation.requestedAt: "2026-12-15T19:30:53Z"
archivedAt: "2026-12-15T19:31:56Z"
resolution:
  outcome: "completed"
  note: "Herdra saved v1 {\"questionId\":\"92faed02-5f70-4486-8b97-0a18d15c2f5f\",\"kind\":\"look\",\"question\":\"Does this design explain the task status errors and what to fix first?\\nhttp://desktop.tail1cefc.ts.net:8228/p/jh0CXmoV8aY\\nChecked: Reviewed six before/after pairs and the reader’s wait logic. The Playoffs owner mismatch is confirmed; the background job explanation is still provisional.\\n\\n## Summary\\nThe first priority is to let the verified new owner clear an old wait without touching your holds. Then correct who may report status and stop labelling queued answers as blocked. This accepts the design only, not implementation.\\n\\n## Findings\\nThe report distinguishes a busy recipient from a missing one, partial work from completed delivery, and temporary jobs from idle shells. It proposes changes in Herdra, Pi and possibly Herdr. No change to Tandem itself is proposed.\",\"reviewer\":\"Algorant\",\"action\":\"accept\",\"note\":\"Yes\",\"feedback\":\"Yes this explains things, but I need to start a brand new task exploring why sideshow reports and herdra reports are ignoring the lookbook guidance and basically ONLY doing mermaid diagrams. separate investigation, report, propsal, and fixes.\",\"binding\":{\"task\":\"tandem:task-136\",\"owner\":\"Herdra\",\"assignee\":\"pi:task-state-routing-design\",\"from\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"to\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"target\":\"t6hb\",\"mode\":\"window\",\"journal\":{\"message\":\"ma56b8bda\"}}}"
  reviewer: "cli"
---

## Description

Algorant explicitly parked this follow-up for future requirements planning. Do not begin until he resumes. The six-case investigation is complete (herdra:task-487): http://desktop.tail1cefc.ts.net:8228/p/rCbGmq5ekg0

On resumption, establish the desired behavior and compare possible fixes before deciding what belongs in Tandem versus Herdra, Pi or Herdr. Cover self-owned external wait/clear distinct from a human hold, verified ownership transfer and stale waits, truthful visibility of temporary background jobs, and the difference between inbox receipt, delivery, follow-through and closure. Use the six cases to define acceptance criteria, failure cases and isolated verification. Recheck what related sweep work has already resolved. No implementation authorized.

## Feedback

- 2026-12-15T19:21:10Z (cli): Herdra saved v1 {"questionId":"dceb4218-dff1-443e-a567-2383460c1e5e","kind":"planning","question":"Which task status problems should the first design cover?\n\n## Summary\nStart with false Idle and Pending labels, who owns the next action, and whether a background job counts as active. Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\n\n## Scope\n- **Task ownership and status**\n  - Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\n\n## Plan\n1. Start with false Idle and Pending labels, who owns the next action, and whether a background job counts as active.\n\n## Files\nNone","reviewer":"Algorant","action":"reply","note":"Yes","binding":{"task":"tandem:task-136","owner":"Herdra","assignee":"Herdra","from":{"core":"4f41679cd3e638886f11314eed6e70b7","terminal":"t6hb"},"to":{"core":"4f41679cd3e638886f11314eed6e70b7","terminal":"t6hb"},"target":"t6hb","mode":"window","journal":{"message":"m1db13198"}}}
