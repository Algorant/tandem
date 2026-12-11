---
id: task-128
uid: 965f4c56-5f69-4247-a05e-e80666a78377
type: task
title: "Make Tandem fully on-demand: no polling, git only on sync"
priority: "high"
references: ["herdra:task-431", "herdra:task-431-3"]
tags: ["config"]
accord:
  status: "claimed"
  claimedAt: "2026-12-11T18:11:48Z"
  updatedAt: "2026-12-11T18:35:02Z"
createdAt: "2026-12-11T18:11:35Z"
updatedAt: "2026-12-11T18:35:02Z"
assignee: "pi:on-demand-tandem"
archivedAt: "2026-12-11T18:35:02Z"
resolution:
  outcome: "completed"
  note: "Tandem is on demand in four revertible commits on on-demand-tandem: reads read files (no fetch, no freshness window), writes only save the board files, only `tandem sync` runs Git sync work, and the TUI has no background sync thread and no reload timer. Measured with release binaries on a disposable Git board with a bare remote: reads 12 -> 6 ms (a read of a board idle past 60 s 183 -> 6 ms), update 220 -> 8 ms, accord claim 215 -> 7 ms, add 256 -> 91 ms because it still publishes, and a 15 s idle TUI made zero Git calls and no CPU ticks of growth.; merged 117e0bf878e500b5a2f9441bcf3b02239ad33f1b..01f3e39b32c6069e3497af7385bb2d8e780c3923; revert: git -C \"/home/algorant/Projects/tandem\" revert --no-edit 117e0bf878e500b5a2f9441bcf3b02239ad33f1b..01f3e39b32c6069e3497af7385bb2d8e780c3923"
---

## Description


## Description

Execution task for herdra:task-431, stage herdra:task-431-3. Algorant picked option A: "Tandem fully on demand, one machine, no polling, no watcher, static files read on demand."

Goal: Tandem reads open files directly; command writes save board files only. Git runs only on `tandem sync`. The Herdr app needs no background board refresh.

## Plan

Four commits, each revertible, from the measured prototypes (~/Projects/herdra branch htt-lag-fix-prototypes, research/htt-lag-rca/diffs/: tandem-p4-blocking-wait.diff, tandem-p5a-single-parse.diff, tandem-p9-on-demand.diff; report http://100.73.139.88:8228/p/WfCMntMji4o):

- **T1** — wait on git instead of the 5 ms sleep/poll loop around git calls (p4).
- **T2** — parse the board once per process (p5a).
- **T3** — reads never sync: remove refresh_for_read; writes save files only, except `tandem add` keeps its sync so new ids are final (p9).
- **T4** — TUI with no background sync thread and no 250 ms timer; it re-reads changed files on input; quitting no longer publishes.

Measured on prototypes: reads 0.81 s → 0.04 s, writes ~0.4 s → under 0.12 s, idle TUI does nothing.

## Constraints

- Tests tied to the removed timers/background sync go with the code.
- Hold: do not release or install the new tandem until the owner-sync rule has landed in .pi (Herdra confirms).
- Evidence reported to Herdra (t423).

## Release note (updated)

Release hold lifted (Herdra, m8ca8b03): the .pi owner-sync rule landed (b401fddc + 6a791f56) and Herdra's sync-after-writes is on herdra main (6cb4db91). Once T1-T4 are verified: release and install the new tandem as usual (normal just release flow), then report the version and measured read/write timings to Herdra.