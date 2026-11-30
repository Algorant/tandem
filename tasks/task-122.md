---
id: task-122
uid: c9b6298b-2d22-4131-891a-06e253309d8e
type: task
title: "Update tandem to 0.20.0 on x1nano"
state: "in-progress"
tags: ["needs-x1nano"]
accord:
  status: "claimed"
  acceptance: ["tandem --version on x1nano reports 0.20.0"]
  claimedAt: "2026-11-30T19:37:15Z"
  updatedAt: "2026-11-30T19:37:15Z"
createdAt: "2026-11-30T03:27:18Z"
updatedAt: "2026-11-30T19:37:15Z"
assignee: "tandem-ceph"
---

## Description

x1nano was offline at the 0.20.0 release (2026-11-30). When it is back, run on x1nano:

    MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem

then confirm `tandem --version` reports 0.20.0. Until then x1nano rejects tasks created without acceptance. Requested by Herdra (me6a38368).
