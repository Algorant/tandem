#!/usr/bin/env bash
# Real terminal gate: run the real `tandem tui` binary in a real PTY (an hc
# terminal) over a temporary Git-backed board, check that it starts, navigates
# every top-level view and quits cleanly, and read what it drew from the screen.
# Usage: scripts/tests/test_tui_gate.sh PATH/TO/tandem   (a built binary)
set -euo pipefail
binary="${1:-}"
if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "Usage: $0 PATH/TO/tandem (an executable, already built)" >&2
    exit 2
fi
binary="$(realpath "$binary")"
for tool in hc jq git; do
    command -v "$tool" >/dev/null || { echo "TUI gate needs $tool on PATH." >&2; exit 2; }
done

dir="$(mktemp -d "${TMPDIR:-/tmp}/tandem-tui-gate.XXXXXX")"
term=""
cleanup() {
    if [[ -n "$term" ]]; then
        hc kill "$term" >/dev/null 2>&1 || true
        hc rm "$term" >/dev/null 2>&1 || true
    fi
    rm -rf "$dir"
}
trap cleanup EXIT

(
    cd "$dir"
    git init --quiet
    git config user.name 'Tandem TUI gate'
    git config user.email tui-gate@example.invalid
    printf 'Tandem TUI gate\n' > README.md
    git add README.md
    git commit --quiet -m 'baseline'
    "$binary" init --title 'TUI gate' >/dev/null
    "$binary" add task 'Gate alpha task' >/dev/null
    "$binary" add task 'Gate beta task' >/dev/null
    "$binary" add task 'Gate finished task' >/dev/null
    "$binary" add decision 'Gate decision' >/dev/null
    "$binary" complete task-3 >/dev/null 2>&1
)

term="$(hc run --bg --no-notify --json --cwd "$dir" -- "$binary" tui | jq -er .address)"

# Poll the rendered screen for TEXT (bounded, 10 seconds).
await() {
    local text="$1" screen=""
    for _ in $(seq 1 100); do
        screen="$(hc read "$term")"
        if grep -qF -- "$text" <<< "$screen"; then
            return 0
        fi
        sleep 0.1
    done
    echo "TUI gate failed: never saw '$text' on screen. Last screen:" >&2
    printf '%s\n' "$screen" | grep -v '^│ *│$' >&2
    exit 1
}
press() { hc keys "$term" "$1" >/dev/null; }

await 'Gate alpha task'                       # starts and draws the Board
await 'Board (2)'
await 'Logs (1)'
await 'Decisions (1)'
await 'Selected task-1'
press j;     await 'Selected task-2'          # list navigation
press k;     await 'Selected task-1'
press 4;     await 'Gate decision'            # Decisions
press 3;     await 'Always rules'             # Rules
press 2;     await 'Gate finished task'       # Logs
press 1;     await 'Gate beta task'           # back to the Board
press enter; await 'Enter close preview'      # task preview opens
press esc
for _ in $(seq 1 100); do                     # q quits with exit 0
    press q 2>/dev/null || true
    sleep 0.1
    state="$(hc get "$term" --json | jq -r '.state')"
    [[ "$state" == finished ]] && break
done
status="$(hc get "$term" --json | jq -r '.exit_code')"
if [[ "$state" != finished || "$status" != 0 ]]; then
    echo "TUI gate failed: tandem tui did not exit 0 on q (state=$state exit_code=$status)." >&2
    exit 1
fi
echo 'PASS: real-terminal TUI startup, Board/Logs/Rules/Decisions navigation, task preview and clean quit.'
