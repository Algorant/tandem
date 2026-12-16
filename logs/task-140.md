---
id: task-140
uid: 06352cee-095c-4060-ae08-7b4277d1740f
type: task
title: "Release 0.24.0 with tandem show --children"
effort: "small"
assignee: "tandem"
tags: ["cli", "release"]
accord:
  status: "accepted"
  acceptance: ["tandem 0.24.0 is published: annotated tag tandem-v0.24.0, non-draft non-prerelease GitHub Release with curated notes and all required nonempty assets, verified by the release recipe.", "MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem installs 0.24.0, and the installed tandem --version reports exactly 0.24.0.", "The installed binary prints ordered children with state and last log line for herdra:task-518, and the version plus that output are reported to Herdra."]
  claimedAt: "2026-12-16T22:33:17Z"
  deliveredAt: "2026-12-16T22:40:09Z"
  summary: "Released 0.24.0 with tandem show --children and one-write complete; mise and the public installer both install 0.24.0 and the flag works on the herdra board."
  evidence: ["Annotated tag tandem-v0.24.0 and non-draft, non-prerelease GitHub Release https://github.com/Algorant/tandem/releases/tag/tandem-v0.24.0 verified by the release recipe with curated notes and 13 nonempty assets; main pushed to origin (9 local commits, 5b8a380..7ad33b1 plus 5d853b0..64b9a50).", "MISE_USE_VERSIONS_HOST=0 mise up github:Algorant/tandem upgraded 0.23.0+061c657 to 0.24.0; tandem --version reports 0.24.0 from /home/algorant/.local/share/mise/installs/github-algorant-tandem/latest/tandem.", "Isolated installer smoke test (temp CARGO_HOME and HOME, curl -fsSL https://trytandem.dev/install.sh | sh) reports 0.24.0 and is byte-identical to the mise binary, sha256 b005098f80c94104988b56e40cdae89bfb2459f19eb86b5d94a1126f31e10f09.", "Installed 0.24.0 binary on the herdra board printed Children: 7 with per-child state, accord, ledger event and title for herdra:task-518 and exited 0.", "First release attempt failed before any tag or push on the site's bun audit (vite 8.3.4 critical advisory); fixed by refreshing vite to 8.4.4 within astro's range, audit clean, committed as 7ad33b1."]
  filesChanged: ["RELEASES.md", "tandem/Cargo.toml", "tandem/Cargo.lock", "site/bun.lock"]
  updatedAt: "2026-12-16T22:40:09Z"
createdAt: "2026-12-16T22:33:17Z"
updatedAt: "2026-12-16T22:40:09Z"
archivedAt: "2026-12-16T22:40:09Z"
resolution:
  outcome: "completed"
---

## Description


## Ask

Algorant chose A on herdra:task-522 (relayed by Herdra): push tandem `main` and cut a release with the normal release process, then confirm `mise up` installs it and `tandem show task-518 --children` works on the herdra board with the installed binary, and report the version and output back to Herdra.

Herdra coordinates this ask on its own board (herdra:task-522); its prose link to this record is the cross-board pointer.

## Scope

Release the two local commits 13ec44f (`show --children`) and 1fa7edd (rule-ID usage guard) through `just release`, following tandem/RELEASE.md: curated `## 0.24.0` notes, local gates, annotated tag, GitHub Release verification, installed-binary verification.

