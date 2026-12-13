---
id: task-135
uid: 320bfe9b-11f4-4dc0-82a3-e14704210515
type: task
title: "Stop naming a Tandem version in current guidance"
references: ["herdra:task-434"]
tags: ["docs"]
accord:
  status: "claimed"
  claimedAt: "2026-12-13T21:53:14Z"
  updatedAt: "2026-12-13T21:53:50Z"
createdAt: "2026-12-13T21:52:58Z"
updatedAt: "2026-12-13T21:53:50Z"
assignee: "pi:remove-stale-version-claims"
archivedAt: "2026-12-13T21:53:50Z"
resolution:
  outcome: "completed"
  note: "Removed the 0.17.x version claims from AGENTS.md, docs/cli/index.md and docs/agents/index.md; wording now says \"the same installed Tandem release\". Protocol 0.5.0 is kept and release notes are untouched.; merged a15c73e12a62c343d2ffd7e0e7f14f35b439043f..a724526a18e8ba35dc2c4b93b50da26bbc69f36b; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit a15c73e12a62c343d2ffd7e0e7f14f35b439043f..a724526a18e8ba35dc2c4b93b50da26bbc69f36b"
---

## Description


## Description

TD-08 from herdra:task-434, approved by Algorant as Choice A. Replace stale `0.17.x` references in current Tandem guidance with wording about the installed tandem, or remove the version claim where the sentence is about compatibility. Scope: AGENTS.md, docs/cli/index.md, docs/agents/index.md, and their site/src/content/docs copies.

