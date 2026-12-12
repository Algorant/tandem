---
id: task-133
uid: 856d15dc-0e7f-4a45-8b3a-4137db2e289a
type: task
title: "Cut over to real Tandem checks"
references: ["herdra:task-434", "tandem:task-131", "herdra:task-434-7"]
accord:
  status: "claimed"
  claimedAt: "2026-12-12T15:53:39Z"
  updatedAt: "2026-12-12T16:03:31Z"
createdAt: "2026-12-12T15:53:30Z"
updatedAt: "2026-12-12T16:03:31Z"
assignee: "pi:private-test-cutover"
archivedAt: "2026-12-12T16:03:31Z"
resolution:
  outcome: "completed"
  note: "Manus Private test cutover [task-133] finished by its starter: private-test-cutover → main integrated at a15c73e12a62.; merged a15c73e12a62c343d2ffd7e0e7f14f35b439043f..a15c73e12a62c343d2ffd7e0e7f14f35b439043f; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit a15c73e12a62c343d2ffd7e0e7f14f35b439043f..a15c73e12a62c343d2ffd7e0e7f14f35b439043f"
---

## Description

Algorant chose A for TD-02/TD-04: prove one real-terminal startup/navigation gate wired into release checks before removing all 320 in-source tests together. Preserve 11 real-binary e2e files, cover only critical missing ask closure, align guidance, then address suppressed warnings separately. No release, tag, push, install, or reader changes. Report counts, evidence and reversible commits.
