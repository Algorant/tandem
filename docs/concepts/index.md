---
title: Concepts
description: Tasks, Accords, Decisions, Rules, and board sync.
---

## Tasks and Accords

A Task is a unit of work; acceptance criteria are optional for every kind. An Accord records who claimed it and what they delivered. `add task TITLE --claim NAME` creates work directly as in-progress and claimed; otherwise `accord claim` starts it. `accord deliver` records a summary and evidence, and `complete` normally accepts a delivered Task and moves it to Logs; `complete --summary TEXT --evidence TEXT` delivers and accepts a claimed Task in one step. If the result needs a human check, `review --note TEXT` sends it to `validation`; an optional criterion must match one of the Task's acceptance criteria. Each Review has a fresh opaque question ID exposed in list/show. `answer ID --question QID --action reply|decline|accept --note TEXT --json` validates that ID under the board lock; reply returns it to Working, decline archives it canceled/not applied, and accept archives a Look Review as completed. The durable `lastAnswer` receipt remains readable in list/show and the answer row, including after archival. Existing `accord rework` returns work to Working and records feedback under `## Feedback`. Review status is not a stored field.

An Epic groups Tasks; a Task may have leaf Subtasks. Decisions record durable choices and begin as `proposed`. Rules in `.tandem/rules/` give people and agents project guidance.

[![Tasks and review move through the shared work lifecycle.](/images/work-and-review.png)](/images/work-and-review.png)

## Board storage and sync

In a Git repository, `.tandem/` lives in the main worktree, is ignored by source Git, and syncs independently through the repository's `tandem` branch. Linked worktrees use the same board. Board changes are not source commits. tandem manages the branch; do not manually commit or merge it. Board commits use the repository's `git config user.name` and `user.email`, so remotes with commit-author rules accept them; without a configured identity they fall back to `tandem <tandem@localhost>`.

A board outside Git is local to that directory. For multiple machines, install a compatible tandem version everywhere, configure the same remote, and sync the board through `tandem`. Reads and writes work on the files alone: a change stays saved locally and is reported as **pending** until `tandem sync` commits, fetches and pushes it, and stays pending offline until the remote accepts it.

[![Source Git and the tandem-managed board use separate histories.](/images/source-and-tandem-sync.png)](/images/source-and-tandem-sync.png)

If two machines change the same record differently, the remote version remains on the shared board while tandem preserves both versions locally and reports a conflict. Inspect it with `tandem sync status`, then resolve the reported record with `tandem sync resolve <id> --keep local|remote|edited`. tandem may also hold back a local edit that would make the shared board invalid; fix the reported record and sync again. A conflict or held edit does not discard the saved local work.

[![A same-record conflict is preserved for resolution.](/images/sync-status-conflict.png)](/images/sync-status-conflict.png)

See the [Quickstart](/quick-start/) for a complete Task, and the [CLI reference](/cli/) for sync commands.
