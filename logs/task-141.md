---
id: task-141
uid: 5ec9a166-430e-4b54-9336-4eb350929a06
type: task
title: "Release 0.24.1 restoring resolution on list rows"
effort: "small"
assignee: "tandem"
tags: ["cli", "release"]
accord:
  status: "accepted"
  acceptance: ["tandem 0.24.1 is published with 061c657's change on main: list --json rows carry resolution for archived tasks and null otherwise, matching show.", "0.24.1 installed by mise up; the installed binary lists herdra's archived rows with resolution objects and herdra/bin/herdra tasks list runs without a too-old error.", "Herdra is told what else sits on correct-routing-evidence, private-board-routes and bulk-closure-details beyond main."]
  claimedAt: "2026-12-16T22:43:12Z"
  deliveredAt: "2026-12-16T22:50:29Z"
  summary: "0.24.1 restores resolution on list rows: 061c657 is on main as 388b373, released and installed, and Herdra's board reads are healthy again."
  evidence: ["Herdra's report reproduced: 0.24.0 from main had no resolution field. Fix: cherry-picked 061c657 onto main as 388b373 (docs conflict resolved keeping both the --children paragraph and the resolution paragraph); cargo test --release 13/13 suites ok, fmt and clippy -D warnings clean.", "Tag tandem-v0.24.1 with non-draft, non-prerelease GitHub Release https://github.com/Algorant/tandem/releases/tag/tandem-v0.24.1 verified by just release with curated notes and all required nonempty assets.", "mise up installed 0.24.1 after clearing stale cached GitHub latest entries (MISE_USE_VERSIONS_HOST=0 alone still resolved 0.24.0); tandem --version reports 0.24.1 and the isolated public-installer smoke test matches the mise binary, sha256 996398966cbb6e89f66b2fd4312cf96c28a6c6cc657c4d7af43f21d5af32ecd2.", "herdra board with the installed binary: list --json --scope archived returns 759 rows, all 759 carrying resolution and none null; active rows carry resolution: null. herdra tasks list and herdra tasks check exit 0 with no too-old line, and check reports Review 3/3, Active 4/4, Pending 5/5, Done 35/35 with 0 errors.", "Branch survey: bulk-closure-details holds only 061c657; private-board-routes adds 825188e; correct-routing-evidence adds 825188e and 8e562f7 (managed private GitHub route proof, unpublished and not needed by herdra/bin, which reads resolution, lastAnswer, accordStatus, validation, questionId, question, tags, archivedAt, parentId plus show --json and sync status --json)."]
  filesChanged: ["docs/cli/index.md", "tandem/src/app/dto.rs", "RELEASES.md", "tandem/Cargo.toml", "tandem/Cargo.lock"]
  updatedAt: "2026-12-16T22:50:29Z"
createdAt: "2026-12-16T22:43:12Z"
updatedAt: "2026-12-16T22:50:29Z"
archivedAt: "2026-12-16T22:50:29Z"
resolution:
  outcome: "completed"
---

## Description


## Ask

Urgent regression reported by Herdra on herdra:task-522: 0.24.0 dropped `resolution` from `tandem list --json`, which the previously installed build (0.23.0+061c657) carried. Herdra window fails every board read with "its tandem is too old ... has no resolution", so Review and Done totals are unknown.

Cause: 061c657 "Expose resolution on list rows" only ever lived on correct-routing-evidence, private-board-routes and bulk-closure-details, never on main.

## Scope

Land that one change on main (survey the three branches and report anything else Herdra may rely on, without merging them wholesale), cut 0.24.1, install it, and confirm archived list rows carry `resolution` and herdra/bin/herdra tasks list runs without a too-old error.

