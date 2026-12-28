#!/usr/bin/env bash
set -euo pipefail

binary=$1
mode=${2:-save}
case "$mode" in
    save|miss-save) ;;
    *) echo "Unknown GUI test mode: $mode" >&2; exit 2 ;;
esac
test_dir=$(mktemp -d)
gui_pid=
cleanup() {
    local status=$?
    if [[ -n "$gui_pid" ]]; then
        kill "$gui_pid" 2>/dev/null || true
        wait "$gui_pid" 2>/dev/null || true
    fi
    if (( status != 0 )); then
        cat "$test_dir/gui.log" >&2
    fi
    rm -r -- "$test_dir"
}
trap cleanup EXIT

export XDG_CONFIG_HOME="$test_dir/config"
export XDG_DATA_HOME="$test_dir/data"
export XDG_SESSION_TYPE=x11
unset WAYLAND_DISPLAY
printf 'Original text\n' > "$test_dir/original.txt"
cp "$test_dir/original.txt" "$test_dir/document.txt"
printf 'Saved by clicking the GUI menu' > "$test_dir/expected.txt"

"$binary" --gui "$test_dir/document.txt" > "$test_dir/gui.log" 2>&1 &
gui_pid=$!
window=$(timeout 20s xdotool search --sync --onlyvisible --pid "$gui_pid" --name '^rnotepad\+\+$')
# Xvfb has no window manager: focus directly rather than using EWMH activation.
timeout 5s xdotool windowfocus --sync "$window"
xdotool mousemove --window "$window" 180 140 click 1
xdotool key --clearmodifiers ctrl+a
xdotool type --clearmodifiers --delay 20 'Saved by clicking the GUI menu'
if [[ "$mode" == save ]]; then
    # The first row of the top panel is New, Open, Save, Export, Print.
    xdotool mousemove --window "$window" 99 12 click 1
else
    # Deliberately click the editor instead of Save for the negative control.
    xdotool mousemove --window "$window" 180 140 click 1
fi

for ((attempt = 0; attempt < 50; attempt++)); do
    kill -0 "$gui_pid"
    if cmp -s "$test_dir/expected.txt" "$test_dir/document.txt"; then
        echo 'Linux GUI: mouse-click Save produced the expected bytes'
        exit 0
    fi
    sleep 0.1
done
if cmp "$test_dir/expected.txt" "$test_dir/document.txt"; then
    exit 0
else
    comparison_status=$?
    if (( comparison_status == 1 )); then
        if [[ "$mode" == miss-save ]]; then
            cmp "$test_dir/original.txt" "$test_dir/document.txt"
        fi
        exit 42
    fi
    exit "$comparison_status"
fi
