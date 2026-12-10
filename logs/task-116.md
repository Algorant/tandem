---
id: task-116
uid: 1e919897-d6aa-4f49-be4f-f1727e10d57e
type: task
title: "Polish the current read-only web view"
priority: "high"
effort: "medium"
references: ["task-75", "task-115"]
relatedFiles: ["tandem/src/web/app.css", "tandem/src/web/index.html", "tandem/src/web/ui.js", "site/public/images/web-read-only.png"]
tags: ["ui", "web"]
accord:
  status: "blocked"
  acceptance: ["Existing read-only web view receives a bounded CSS-only Verdigris styling pass without markup/JS/API/server behavior changes.", "No automated VHS/headless/Obscura captures are run after the stop instruction; owned running capture jobs are stopped. Any displayed plain still must already exist and be labelled accurately.", "Code checks and a concise candidate report are delivered for Algorant’s pick before publication; no new capture needed or claimed. Full task-75 remains deferred."]
  claimedAt: "2026-11-17T21:42:24Z"
  validation: ["$ cargo check --manifest-path tandem/Cargo.toml", "$ git diff --check"]
  constraints: ["PARKED: no work, capture, restart or publication until Algorant explicitly scopes this Task.", "Retain local draft branch web-view-visual-polish at acbbd76 and checkout; no merge, push or discard without new authority.", "Manus is closed; do not infer active work from its recorded assignee. Full task-75 remains deferred."]
  note: "Algorant viaHerdra m1c404fd1: \"who ordered all this stuff to be done? all these polish tasks seem to require at least some sort of scoping by me before you even start\". Stop and park; earlier Herdra launch was not Algorant-scoped authority. No public changes. Retain any local work/branch; close manus. Restart only after Algorant scopes it."
  updatedAt: "2026-11-17T21:52:47Z"
createdAt: "2026-11-17T21:42:06Z"
updatedAt: "2026-12-10T16:11:27Z"
assignee: "pi:web-view-visual-polish"
archivedAt: "2026-12-10T16:11:27Z"
resolution:
  outcome: "canceled"
  note: "Algorant approved orchestration-audit finding TD-06 (herdra:task-406, stage herdra:task-406-11): cancel this task and remove the parked worktree. Its one unmerged commit acbbd76 is preserved as tag preserved/task-116-web-view-polish."
---
## PARKED — Algorant scope required
Herdra m1c404fd1 confirmed this launch was made without Algorant’s own scoping; do not treat the earlier Herdra brief as his scope approval. Algorant: "who ordered all this stuff to be done? all these polish tasks seem to require at least some sort of scoping by me before you even start".

Work stopped; Task blocked. Native manus closed; no owned sample-server/browser/terminal remains. CSS-only draft checkpoint acbbd76 is retained locally on branch web-view-visual-polish and its existing worktree; nothing merged or pushed. Main remains7b9753b. No further implementation/capture/publication until Algorant scopes it. Historical brief below is superseded by this stop.


## Description

## Request
Algorant, viaHerdra m48c4cecf (2026-11-17): "I have an ai meetup to go to and I want all my repos in decent shape before I go so I need to do all tehse polish tasks." Earlier the web view "looks very ugly".

Today authorizes ONLY one bounded visual polish of the existing single-workspace read-only web view: Verdigris palette, spacing, typography and layout, so a new Showcase still looks decent. Aim to deliver the preview within an hour. This standalone execution Task links task-75 rather than resuming/closing its much larger deferred multi-project orchestration reimagining.

## Scope
One manus pass in an isolated worktree. Inspect current CSS/markup, propose a short concrete styling plan, then implement the bounded candidate on its branch. Prefer CSS changes; markup/JS only minimally if presentation requires it. Keep current Board/Task/Rules/Decisions functionality and DOM behavior, no new product features. Replace the existing web-read-only PNG with a real still of the candidate from a fresh isolated, illustrative sample workspace; no personal/live-board data.

Show genuine BEFORE and AFTER from the real app against the same sample data in ONE Sideshow post in existing tandem docs site session yf_6Zb7WQVc. Also show the candidate still against GitHub-dark README context, clearly only a proposal: the published README deliberately excludes this image and must not be changed without Algorant selecting it. No new standalone sessions, no new demo/movie or broad documentation review.

## Exclusions and gate
No revival of full task-75, orchestration, multi-project/plugin architecture, API/data-model/Rust backend semantics, network/hosting/binding changes, frontend framework/dependency campaign, tool installs, tests/mocks/fixtures, TUI changes, binary release or live app restart. No public merge/push/release or README insertion until Algorant picks. Use one sequential finite capture pass and one disposable browser; no parallel capture services or repeated render investigations. Preserve existing loopback/read-only/security behavior; cleanup owned processes/sample/profile. Report blockers early rather than extending scope.


## Capture automation stopped — latest Algorant instruction
Algorant viaHerdra m28885127: "stop any vhs captures at the moment. I don't want these automated". Stop owned running captures; no VHS, headless capture, new Obscura screenshot pass or automated before/after. Styling-only work may continue. Use a plain still only if one ALREADY EXISTS, with accurate provenance; no newly generated still. This overrides earlier capture acceptance. No public changes. Await explicit permission before any new capture workflow.