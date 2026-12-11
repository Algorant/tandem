---
title: TUI
description: Browse and work local tandem boards in the terminal.
---

## Terminal UI

Run `tandem tui` to open the board discovered from the current directory. Press `w` for the session board chooser, which shows local activity and recorded assignees; press `Enter` to open the selected board in the full TUI. Add an existing board with `Ctrl-A`; switch away from a board, then use `Ctrl-D` to remove it from the session. Session membership is temporary and is forgotten when the TUI exits. `tandem tui --add-workspace PATH` can seed more boards for one invocation; repeat the flag to add more.

The TUI reads the board files and reads them again when you act, so an outside edit appears on your next keypress. Nothing syncs in the background and quitting publishes nothing; run `tandem sync` when you want the board committed and pushed. While the workspace chooser is open, each board's local summary refreshes about every five seconds.

[![tandem TUI with its board tabs and task list.](/images/tui-board.png)](/images/tui-board.png)

[![Session activity and recorded assignees in the chooser.](/images/tui-session-activity.png)](/images/tui-session-activity.png)

The full TUI has Board, Logs, Rules, and Decisions views. Switch with `1`–`4` or the mouse; press `?` for the current key reference.

[![The full TUI opened on a selected session board.](/images/tui-full-board-selection.png)](/images/tui-full-board-selection.png)

### Rules

The Rules view shows every rule, including disabled ones, marked **On** or **Off**. Press **Space** on the selected rule, or click **Turn on / Turn off**, to toggle it; **Enter** opens or closes its preview. A disabled rule keeps its ID and text, so turning it back on restores the same rule. Toggling a rule does not change what a running agent has already read.

See [Configuration](/reference/configuration/) for TUI themes and Board badges. Board storage and sync behavior are covered in [Concepts](/concepts/#board-storage-and-sync).
