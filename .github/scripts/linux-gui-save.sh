#!/usr/bin/env bash
set -euo pipefail

binary=$1
mode=${2:-save}
case "$mode" in
    save|miss-save|replace-save|miss-replace) ;;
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
if [[ "$mode" == *replace* ]]; then
    export RNP_GUI_TEST_LOCATORS=1
    printf 'alpha needle\r\nneedle beta needle\r\nkeep café\r\n' > "$test_dir/original.txt"
    printf 'alpha PATCH\r\nPATCH beta PATCH\r\nkeep café\r\n' > "$test_dir/expected.txt"
else
    printf 'Original text\n' > "$test_dir/original.txt"
    printf 'Saved by clicking the GUI menu' > "$test_dir/expected.txt"
fi
cp "$test_dir/original.txt" "$test_dir/document.txt"

"$binary" --gui "$test_dir/document.txt" > "$test_dir/gui.log" 2>&1 &
gui_pid=$!
window=$(timeout 20s xdotool search --sync --onlyvisible --pid "$gui_pid" --name '^rnotepad\+\+$')
# Xvfb has no window manager: focus directly rather than using EWMH activation.
timeout 5s xdotool windowfocus --sync "$window"
click() {
    xdotool mousemove --window "$window" "$1" "$2" click 1
}
if [[ "$mode" == *replace* ]]; then
    coordinates=
    for ((attempt = 0; attempt < 100; attempt++)); do
        kill -0 "$gui_pid"
        coordinates=$(sed -n 's/^RNP_GUI_LOCATORS //p' "$test_dir/gui.log" | tail -n 1)
        [[ -n "$coordinates" ]] && break
        sleep 0.1
    done
    read -r find_x find_y replace_x replace_y all_x all_y save_x save_y <<< "$coordinates"
    [[ "$save_y" =~ ^[0-9]+$ ]]
    click "$find_x" "$find_y"
    xdotool type --clearmodifiers --delay 20 needle
    click "$replace_x" "$replace_y"
    xdotool type --clearmodifiers --delay 20 PATCH
    if [[ "$mode" == replace-save ]]; then
        click "$all_x" "$all_y"
    else
        click "$replace_x" "$replace_y"
    fi
    cmp "$test_dir/original.txt" "$test_dir/document.txt"
    click "$save_x" "$save_y"
else
    click 180 140
    xdotool key --clearmodifiers ctrl+a
    xdotool type --clearmodifiers --delay 20 'Saved by clicking the GUI menu'
    if [[ "$mode" == save ]]; then
        click 99 12
    else
        click 180 140
    fi
fi

for ((attempt = 0; attempt < 50; attempt++)); do
    kill -0 "$gui_pid"
    if cmp -s "$test_dir/expected.txt" "$test_dir/document.txt"; then
        echo "Linux GUI ($mode): mouse-click Save produced the expected bytes"
        exit 0
    fi
    sleep 0.1
done
if cmp "$test_dir/expected.txt" "$test_dir/document.txt"; then
    exit 0
else
    comparison_status=$?
    if (( comparison_status == 1 )); then
        if [[ "$mode" == miss-* ]]; then
            cmp "$test_dir/original.txt" "$test_dir/document.txt"
        fi
        exit 42
    fi
    exit "$comparison_status"
fi
