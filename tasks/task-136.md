---
id: task-136
uid: 0f53dd42-c8f4-40ee-82df-5354151f8072
type: task
title: "Explore task-state and routing fixes"
state: "in-progress"
references: ["http://desktop.tail1cefc.ts.net:8228/p/rCbGmq5ekg0"]
tags: ["ask", "herdra-self", "herdra-report-rCbGmq5ekg0"]
accord:
  status: "rework"
  claimedAt: "2026-12-15T17:44:50Z"
  reviewer: "cli"
  note: "Herdra saved v1 {\"questionId\":\"dceb4218-dff1-443e-a567-2383460c1e5e\",\"kind\":\"planning\",\"question\":\"Which task status problems should the first design cover?\\n\\n## Summary\\nStart with false Idle and Pending labels, who owns the next action, and whether a background job counts as active. Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\\n\\n## Scope\\n- **Task ownership and status**\\n  - Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\\n\\n## Plan\\n1. Start with false Idle and Pending labels, who owns the next action, and whether a background job counts as active.\\n\\n## Files\\nNone\",\"reviewer\":\"Algorant\",\"action\":\"reply\",\"note\":\"Yes\",\"binding\":{\"task\":\"tandem:task-136\",\"owner\":\"Herdra\",\"assignee\":\"Herdra\",\"from\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"to\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"target\":\"t6hb\",\"mode\":\"window\",\"journal\":{\"message\":\"m1db13198\"}}}"
  updatedAt: "2026-12-15T19:21:10Z"
createdAt: "2026-12-15T17:44:48Z"
updatedAt: "2026-12-15T19:21:10Z"
assignee: "Herdra"
lastAnswer.action: "reply"
lastAnswer.assignee: "Herdra"
lastAnswer.note: "Herdra saved v1 {\"questionId\":\"dceb4218-dff1-443e-a567-2383460c1e5e\",\"kind\":\"planning\",\"question\":\"Which task status problems should the first design cover?\\n\\n## Summary\\nStart with false Idle and Pending labels, who owns the next action, and whether a background job counts as active. Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\\n\\n## Scope\\n- **Task ownership and status**\\n  - Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\\n\\n## Plan\\n1. Start with false Idle and Pending labels, who owns the next action, and whether a background job counts as active.\\n\\n## Files\\nNone\",\"reviewer\":\"Algorant\",\"action\":\"reply\",\"note\":\"Yes\",\"binding\":{\"task\":\"tandem:task-136\",\"owner\":\"Herdra\",\"assignee\":\"Herdra\",\"from\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"to\":{\"core\":\"4f41679cd3e638886f11314eed6e70b7\",\"terminal\":\"t6hb\"},\"target\":\"t6hb\",\"mode\":\"window\",\"journal\":{\"message\":\"m1db13198\"}}}"
lastAnswer.questionId: "dceb4218-dff1-443e-a567-2383460c1e5e"
---

## Description

Algorant explicitly parked this follow-up for future requirements planning. Do not begin until he resumes. The six-case investigation is complete (herdra:task-487): http://desktop.tail1cefc.ts.net:8228/p/rCbGmq5ekg0

On resumption, establish the desired behavior and compare possible fixes before deciding what belongs in Tandem versus Herdra, Pi or Herdr. Cover self-owned external wait/clear distinct from a human hold, verified ownership transfer and stale waits, truthful visibility of temporary background jobs, and the difference between inbox receipt, delivery, follow-through and closure. Use the six cases to define acceptance criteria, failure cases and isolated verification. Recheck what related sweep work has already resolved. No implementation authorized.

## Feedback

- 2026-12-15T19:21:10Z (cli): Herdra saved v1 {"questionId":"dceb4218-dff1-443e-a567-2383460c1e5e","kind":"planning","question":"Which task status problems should the first design cover?\n\n## Summary\nStart with false Idle and Pending labels, who owns the next action, and whether a background job counts as active. Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\n\n## Scope\n- **Task ownership and status**\n  - Map the six known incidents to expected behavior and propose the smallest changes. No implementation.\n\n## Plan\n1. Start with false Idle and Pending labels, who owns the next action, and whether a background job counts as active.\n\n## Files\nNone","reviewer":"Algorant","action":"reply","note":"Yes","binding":{"task":"tandem:task-136","owner":"Herdra","assignee":"Herdra","from":{"core":"4f41679cd3e638886f11314eed6e70b7","terminal":"t6hb"},"to":{"core":"4f41679cd3e638886f11314eed6e70b7","terminal":"t6hb"},"target":"t6hb","mode":"window","journal":{"message":"m1db13198"}}}
