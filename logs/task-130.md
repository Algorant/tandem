---
id: task-130
uid: 841f0187-c3bb-452b-b538-4f61f4f644b5
type: task
title: "Update tandem to 0.22.0 on x1nano"
tags: ["needs-x1nano", "config"]
accord:
  status: "accepted"
  claimedAt: "2026-12-12T03:21:02Z"
  deliveredAt: "2026-12-12T03:21:02Z"
  summary: "tandem updated to 0.22.0 on x1nano"
  evidence: ["ssh x1nano: MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem -> github:Algorant/tandem 0.20.0 -> 0.22.0; tandem --version = 0.22.0 via ~/.local/share/mise/shims/tandem", "Scratch board on x1nano: complete on an ask without reviewer refused with the ask-close message; --reviewer Algorant completed it with resolution.reviewer Algorant"]
  updatedAt: "2026-12-12T03:21:02Z"
createdAt: "2026-12-11T20:20:30Z"
updatedAt: "2026-12-12T03:21:02Z"
assignee: "tandem-ceph"
archivedAt: "2026-12-12T03:21:02Z"
resolution:
  outcome: "completed"
  note: "x1nano updated to 0.22.0 on reconnect; ask-close guard confirmed there."
---

## Description


## Description

x1nano was offline (tailscale last seen 14h ago) when Tandem 0.22.0 (ask-close guard, herdra:task-435-1) was released and installed on desktop and archbox. When it reconnects: `MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem`, then verify `tandem --version` reports 0.22.0 or later.
