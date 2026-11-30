---
id: task-122
uid: c9b6298b-2d22-4131-891a-06e253309d8e
type: task
title: "Update tandem to 0.20.0 on x1nano"
state: "in-progress"
tags: ["needs-x1nano"]
accord:
  status: "delivered"
  acceptance: ["tandem --version on x1nano reports 0.20.0"]
  claimedAt: "2026-11-30T19:37:15Z"
  deliveredAt: "2026-11-30T19:37:17Z"
  summary: "tandem updated to 0.20.0 on x1nano"
  evidence: ["ssh x1nano: MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem -> Upgraded 1 tool: github:Algorant/tandem 0.19.0 -> 0.20.0", "ssh x1nano: tandem --version reports 0.20.0, resolved at /home/algorant/.local/share/mise/shims/tandem", "ssh x1nano: answer absent, acknowledge absent, review --gate absent, add --hold absent (no rolled-back change present)"]
  updatedAt: "2026-11-30T19:37:17Z"
createdAt: "2026-11-30T03:27:18Z"
updatedAt: "2026-11-30T19:37:17Z"
assignee: "tandem-ceph"
---

## Description

x1nano was offline at the 0.20.0 release (2026-11-30). When it is back, run on x1nano:

    MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem

then confirm `tandem --version` reports 0.20.0. Until then x1nano rejects tasks created without acceptance. Requested by Herdra (me6a38368).
