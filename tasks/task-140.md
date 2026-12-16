---
id: task-140
uid: 06352cee-095c-4060-ae08-7b4277d1740f
type: task
title: "Release 0.24.0 with tandem show --children"
state: in-progress
effort: "small"
assignee: "tandem"
tags: ["cli", "release"]
accord:
  status: "claimed"
  acceptance: ["tandem 0.24.0 is published: annotated tag tandem-v0.24.0, non-draft non-prerelease GitHub Release with curated notes and all required nonempty assets, verified by the release recipe.", "MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem installs 0.24.0, and the installed tandem --version reports exactly 0.24.0.", "The installed binary prints ordered children with state and last log line for herdra:task-518, and the version plus that output are reported to Herdra."]
  claimedAt: "2026-12-16T22:33:17Z"
  updatedAt: "2026-12-16T22:33:17Z"
createdAt: "2026-12-16T22:33:17Z"
updatedAt: "2026-12-16T22:33:17Z"
---

## Description


## Ask

Algorant chose A on herdra:task-522 (relayed by Herdra): push tandem `main` and cut a release with the normal release process, then confirm `mise up` installs it and `tandem show task-518 --children` works on the herdra board with the installed binary, and report the version and output back to Herdra.

Herdra coordinates this ask on its own board (herdra:task-522); its prose link to this record is the cross-board pointer.

## Scope

Release the two local commits 13ec44f (`show --children`) and 1fa7edd (rule-ID usage guard) through `just release`, following tandem/RELEASE.md: curated `## 0.24.0` notes, local gates, annotated tag, GitHub Release verification, installed-binary verification.

