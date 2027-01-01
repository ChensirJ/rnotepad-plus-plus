#!/usr/bin/env bash
set -euo pipefail

binary=$1
mode=${2:-save}
case "$mode" in
    save|miss-save|replace-save|miss-replace|miss-replace-save|open-tabs|undo-redo|edit-keys|menu-edit|find-keys|cursors-menu|gutter-fold) ;;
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
export RNP_GUI_TEST_LOCATORS=1
if [[ "$mode" == gutter-fold ]]; then
    printf 'ALPHA\nBETA\nGAMMA\nlast\nif (x) {\n  y();\n}\n' > "$test_dir/original.txt"
    printf 'alpha\nBETA\nGAMMA\nlast\nif (x) {\n  y();\n}\n' > "$test_dir/expected.txt"
elif [[ "$mode" == cursors-menu ]]; then
    printf 'needle alpha\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n' > "$test_dir/original.txt"
    printf 'NEEDLE alpha\r\nNEEDLE beta NEEDLE\r\nkeep caf\xc3\xa9\r\n' > "$test_dir/expected.txt"
elif [[ "$mode" == find-keys ]]; then
    printf 'alpha needle\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n' > "$test_dir/original.txt"
    printf 'alpha patch\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n' > "$test_dir/expected.txt"
elif [[ "$mode" == menu-edit ]]; then
    printf ' one \n two \n three \n' > "$test_dir/original.txt"
    printf 'one\ntwo\nthree\n' > "$test_dir/expected.txt"
elif [[ "$mode" == edit-keys ]]; then
    printf 'seed text\n' > "$test_dir/original.txt"
    printf 'alpha beta' > "$test_dir/expected.txt"
elif [[ "$mode" == undo-redo ]]; then
    printf 'Before α\r\nKeep café\r\n' > "$test_dir/original.txt"
    printf 'After β' > "$test_dir/expected.txt"
elif [[ "$mode" == *replace* ]]; then
    printf 'alpha needle\r\nneedle beta needle\r\nkeep café\r\n' > "$test_dir/original.txt"
    printf 'alpha PATCH\r\nPATCH beta PATCH\r\nkeep café\r\n' > "$test_dir/expected.txt"
else
    printf 'Original text\n' > "$test_dir/original.txt"
    printf 'Saved by clicking the GUI menu' > "$test_dir/expected.txt"
fi
cp "$test_dir/original.txt" "$test_dir/document.txt"

launch=("$binary" --gui "$test_dir/document.txt")
if [[ "$mode" == open-tabs ]]; then
    export HOME="$test_dir"
    # An isolated Xvfb session has no portal; rfd then uses its real Zenity chooser.
    export DBUS_SESSION_BUS_ADDRESS="unix:path=$test_dir/no-portal"
    export GDK_BACKEND=x11
    launch=("$binary" --gui)
fi
"${launch[@]}" > "$test_dir/gui.log" 2>&1 &
gui_pid=$!
window=$(timeout 20s xdotool search --sync --onlyvisible --pid "$gui_pid" --name '^rnotepad\+\+$')
# Xvfb has no window manager: focus directly rather than using EWMH activation.
timeout 5s xdotool windowfocus --sync "$window"
geometry=$(xdotool getwindowgeometry --shell "$window")
width=$(sed -n 's/^WIDTH=\([0-9]*\)$/\1/p' <<< "$geometry")
height=$(sed -n 's/^HEIGHT=\([0-9]*\)$/\1/p' <<< "$geometry")
[[ -n "$width" && -n "$height" ]]
click() {
    if ! [[ "$1" =~ ^[0-9]+$ && "$2" =~ ^[0-9]+$ ]] || (( $1 >= width || $2 >= height )); then
        echo "Click target $1,$2 is outside the ${width}x${height} editor window" >&2
        return 1
    fi
    xdotool mousemove --window "$window" "$1" "$2" click 1
    sleep 0.15
}
read_locator() {
    local marker=$1 coordinates attempt
    for ((attempt = 0; attempt < 100; attempt++)); do
        kill -0 "$gui_pid"
        coordinates=$(sed -n "s/^$marker //p" "$test_dir/gui.log" | tail -n 1)
        if [[ -n "$coordinates" ]]; then
            printf '%s\n' "$coordinates"
            return 0
        fi
        sleep 0.1
    done
    echo "Missing GUI locator: $marker" >&2
    return 1
}
coordinates=$(read_locator RNP_GUI_LOCATORS)
read -r find_x find_y replace_x replace_y all_x all_y save_x save_y <<< "$coordinates"
editor=$(read_locator RNP_GUI_EDITOR)
read -r editor_x editor_y <<< "$editor"
expect_event() {
    local event=$1 first_line=${2:-1} attempt
    for ((attempt = 0; attempt < 30; attempt++)); do
        kill -0 "$gui_pid"
        if grep -Fxq "$event" < <(tail -n "+$first_line" "$test_dir/gui.log"); then
            return 0
        fi
        sleep 0.1
    done
    echo "Expected GUI action was not observed: $event" >&2
    return 1
}
if [[ "$mode" == undo-redo ]]; then
    history=$(read_locator RNP_GUI_HISTORY)
    read -r undo_x undo_y redo_x redo_y <<< "$history"
    xclip -selection clipboard -target UTF8_STRING -in < "$test_dir/expected.txt"
    click "$editor_x" "$editor_y"
    xdotool key --clearmodifiers --delay 150 ctrl+a ctrl+v
    sleep 0.15
    for stage in edit undo redo; do
        case "$stage" in
            edit) expected=expected.txt ;;
            undo) click "$undo_x" "$undo_y"; expected=original.txt ;;
            redo) click "$redo_x" "$redo_y"; expected=expected.txt ;;
        esac
        click "$save_x" "$save_y"
        cmp "$test_dir/$expected" "$test_dir/document.txt"
        echo "Linux GUI (undo-redo): $stage saved bytes match"
    done
    exit 0
fi
if [[ "$mode" == gutter-fold ]]; then
    fold=$(read_locator "RNP_GUI_FOLD_MARKER 5")
    read -r fold_x fold_y <<< "$fold"
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$fold_x" "$fold_y"
    expect_event "RNP_GUI_STATUS Folded line 5" "$first_line"
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$fold_x" "$fold_y"
    expect_event "RNP_GUI_STATUS Unfolded line 5" "$first_line"
    line1=$(read_locator "RNP_GUI_EDITOR_LINE 1")
    read -r l1_x l1_y <<< "$line1"
    xdotool mousemove --window "$window" "$l1_x" "$l1_y"
    sleep 0.1
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    xdotool mousedown 1
    sleep 0.1
    for step in 1 2 3 4 5; do
        xdotool mousemove --window "$window" $((l1_x + step * 9)) "$l1_y"
        sleep 0.05
    done
    xdotool mouseup 1
    sleep 0.3
    # Software Xvfb occasionally drops a chord right after the drag; retry
    # the lowercase shortcut until the editor reports the status.
    for ((attempt = 0; attempt < 4; attempt++)); do
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        xdotool key --clearmodifiers ctrl+shift+l
        sleep 0.3
        if tail -n "+$first_line" "$test_dir/gui.log" | grep -Fxq "RNP_GUI_STATUS Lowercased 1 selection(s)"; then
            break
        fi
        sleep 0.3
    done
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$save_x" "$save_y"
    expect_event RNP_GUI_SAVED "$first_line"
    cmp "$test_dir/expected.txt" "$test_dir/document.txt"
    echo "Linux GUI (gutter-fold): gutter folded/unfolded and drag selection saved exact bytes"
    exit 0
fi
if [[ "$mode" == cursors-menu ]]; then
    click "$editor_x" "$editor_y"
    sleep 0.2
    menu=$(read_locator RNP_GUI_CURSORS_MENU)
    read -r menu_x menu_y <<< "$menu"
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$menu_x" "$menu_y"
    item=$(read_locator RNP_GUI_CURSORS_ALL)
    read -r item_x item_y <<< "$item"
    click "$item_x" "$item_y"
    expect_event "RNP_GUI_STATUS Selected 3 occurrence(s)" "$first_line"
    # Software Xvfb occasionally drops the chord right after the menu click;
    # retry until the editor reports the uppercase status.
    for ((attempt = 0; attempt < 4; attempt++)); do
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        xdotool key --clearmodifiers ctrl+shift+u
        sleep 0.3
        if tail -n "+$first_line" "$test_dir/gui.log" | grep -Fxq "RNP_GUI_STATUS Uppercased 3 selection(s)"; then
            break
        fi
        sleep 0.3
    done
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$save_x" "$save_y"
    expect_event RNP_GUI_SAVED "$first_line"
    cmp "$test_dir/expected.txt" "$test_dir/document.txt"
    echo "Linux GUI (cursors-menu): Cursors menu selected 3 occurrences and uppercased them"
    exit 0
fi
if [[ "$mode" == find-keys ]]; then
    click "$find_x" "$find_y"
    xdotool key --clearmodifiers ctrl+a
    xdotool type --clearmodifiers --delay 20 needle
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    xdotool key Return
    expect_event "RNP_GUI_STATUS Match selected" "$first_line"
    click "$replace_x" "$replace_y"
    xdotool key --clearmodifiers ctrl+a
    xdotool type --clearmodifiers --delay 20 patch
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    xdotool key Return
    expect_event "RNP_GUI_STATUS Replaced next match" "$first_line"
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$save_x" "$save_y"
    expect_event RNP_GUI_SAVED "$first_line"
    cmp "$test_dir/expected.txt" "$test_dir/document.txt"
    echo "Linux GUI (find-keys): Find/Replace fields with Enter saved exact bytes"
    exit 0
fi
if [[ "$mode" == menu-edit ]]; then
    open_edit_item() {
        local menu item
        menu=$(read_locator RNP_GUI_EDIT_MENU)
        read -r menu_x menu_y <<< "$menu"
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        click "$menu_x" "$menu_y"
        item=$(read_locator "$1")
        read -r item_x item_y <<< "$item"
        click "$item_x" "$item_y"
        expect_event "RNP_GUI_STATUS Trimmed whitespace on 3 line(s)" "$first_line"
    }
    open_edit_item RNP_GUI_EDIT_TRIM
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$save_x" "$save_y"
    expect_event RNP_GUI_SAVED "$first_line"
    printf ' one\n two\n three\n' > "$test_dir/trailing.expected"
    cmp "$test_dir/trailing.expected" "$test_dir/document.txt"
    open_edit_item RNP_GUI_EDIT_TRIM_LEADING
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$save_x" "$save_y"
    expect_event RNP_GUI_SAVED "$first_line"
    cmp "$test_dir/expected.txt" "$test_dir/document.txt"
    echo "Linux GUI (menu-edit): Edit menu trailing and leading trim saved exact bytes"
    exit 0
fi
if [[ "$mode" == edit-keys ]]; then
    click "$editor_x" "$editor_y"
    sleep 0.3
    xdotool key --clearmodifiers ctrl+a
    sleep 0.1
    xdotool type --clearmodifiers --delay 20 "alpha beta"
    sleep 0.3
    # Software Xvfb occasionally drops a chord right after typing; retry the
    # select-all + lowercase chord until the editor reports the status.
    for ((attempt = 0; attempt < 4; attempt++)); do
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        if (( attempt > 0 )); then
            click "$editor_x" "$editor_y"
            sleep 0.2
            xdotool key --clearmodifiers ctrl+a
            sleep 0.1
        fi
        xdotool key --clearmodifiers ctrl+shift+l
        sleep 0.3
        if tail -n "+$first_line" "$test_dir/gui.log" | grep -Fxq "RNP_GUI_STATUS Lowercased 1 selection(s)"; then
            break
        fi
        sleep 0.3
    done
    first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
    click "$save_x" "$save_y"
    expect_event RNP_GUI_SAVED "$first_line"
    cmp "$test_dir/expected.txt" "$test_dir/document.txt"
    echo "Linux GUI (edit-keys): native typing and lowercase chord saved alpha beta"
    exit 0
fi
if [[ "$mode" == open-tabs ]]; then
    printf 'First document\n' > "$test_dir/first.txt"
    printf 'Second document\r\n' > "$test_dir/second.txt"
    cp "$test_dir/first.txt" "$test_dir/first.original"
    cp "$test_dir/second.txt" "$test_dir/second.original"
    open=$(read_locator RNP_GUI_OPEN)
    read -r open_x open_y <<< "$open"
    for name in first second; do
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        click "$open_x" "$open_y"
        # rfd's Zenity fallback does not forward FileDialog::set_title().
        # Target the editor's actual chooser process, not a localized window title.
        dialog=
        for ((attempt = 0; attempt < 100; attempt++)); do
            kill -0 "$gui_pid"
            chooser=$(pgrep -P "$gui_pid" -x zenity || true)
            if [[ "$chooser" =~ ^[0-9]+$ ]]; then
                dialog=$(xdotool search --onlyvisible --pid "$chooser" 2>/dev/null | head -n 1 || true)
                [[ -n "$dialog" ]] && break
            fi
            sleep 0.1
        done
        if [[ -z "$dialog" ]]; then
            echo "Linux GUI (open-tabs): no visible Zenity window for $name.txt" >&2
            ps -o pid,ppid,command --ppid "$gui_pid" >&2 || true
            xdotool search --onlyvisible --name '.*' getwindowname %@ >&2 || true
            exit 124
        fi
        printf 'Linux GUI (open-tabs): %s.txt chooser PID %s, window %s, title: %s\n' \
            "$name" "$chooser" "$dialog" "$(xdotool getwindowname "$dialog")"
        timeout 5s xdotool windowfocus --sync "$dialog"
        # Paste the complete location in one input event so GTK cannot complete
        # individual path components while the driver is still typing them.
        printf '%s' "$test_dir/$name.txt" | xclip -selection clipboard -in
        xdotool key --clearmodifiers ctrl+l
        sleep 0.35
        xdotool key --clearmodifiers --delay 150 ctrl+a ctrl+v
        sleep 0.35
        xdotool key --clearmodifiers Return
        for ((attempt = 0; attempt < 50; attempt++)); do
            if ! xdotool search --onlyvisible --pid "$chooser" >/dev/null 2>&1; then
                break
            fi
            # GTK may consume the first Return to accept a location completion.
            if (( attempt == 10 )) && [[ "$(xdotool getwindowfocus)" == "$dialog" ]]; then
                printf 'Linux GUI (open-tabs): %s.txt chooser still focused; confirming location again\n' "$name"
                xdotool key --clearmodifiers Return
            fi
            sleep 0.1
        done
        if (( attempt == 50 )); then
            echo "Linux GUI (open-tabs): chooser still visible after submitting $name.txt; focus $(xdotool getwindowfocus)" >&2
            xdotool search --onlyvisible --pid "$chooser" getwindowname %@ >&2 || true
            exit 124
        fi
        expect_event "RNP_GUI_ACTIVE $name.txt" "$first_line"
        timeout 5s xdotool windowfocus --sync "$window"
    done
    for name in first second; do
        tab=$(read_locator "RNP_GUI_TAB $name.txt")
        read -r tab_x tab_y <<< "$tab"
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        click "$tab_x" "$tab_y"
        expect_event "RNP_GUI_ACTIVE $name.txt" "$first_line"
        editor=$(read_locator RNP_GUI_EDITOR)
        read -r editor_x editor_y <<< "$editor"
        click "$editor_x" "$editor_y"
        xdotool key --clearmodifiers ctrl+a
        xdotool type --clearmodifiers --delay 20 "Edited $name tab"
        first_line=$(($(wc -l < "$test_dir/gui.log") + 1))
        click "$save_x" "$save_y"
        expect_event RNP_GUI_SAVED "$first_line"
        printf 'Edited %s tab' "$name" > "$test_dir/$name.expected"
        cmp "$test_dir/$name.expected" "$test_dir/$name.txt"
        if [[ "$name" == first ]]; then
            cmp "$test_dir/second.original" "$test_dir/second.txt"
        else
            cmp "$test_dir/first.expected" "$test_dir/first.txt"
        fi
        echo "Linux GUI (open-tabs): $name.txt active, saved bytes match, other file unchanged"
    done
    exit 0
fi
if [[ "$mode" == *replace* ]]; then
    click "$find_x" "$find_y"
    xdotool type --clearmodifiers --delay 20 needle
    click "$replace_x" "$replace_y"
    xdotool type --clearmodifiers --delay 20 PATCH
    if [[ "$mode" == miss-replace ]]; then
        click "$replace_x" "$replace_y"
    else
        click "$all_x" "$all_y"
        expect_event 'RNP_GUI_REPLACED 3'
    fi
    cmp "$test_dir/original.txt" "$test_dir/document.txt"
    if [[ "$mode" == miss-replace-save ]]; then
        click "$editor_x" "$editor_y"
    else
        click "$save_x" "$save_y"
        expect_event RNP_GUI_SAVED
    fi
else
    click "$editor_x" "$editor_y"
    xdotool key --clearmodifiers ctrl+a
    xdotool type --clearmodifiers --delay 20 'Saved by clicking the GUI menu'
    if [[ "$mode" == save ]]; then
        click "$save_x" "$save_y"
    else
        click "$editor_x" "$editor_y"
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
        echo "Linux GUI ($mode): disk byte mismatch" >&2
        od -An -tx1 -N 128 "$test_dir/document.txt" >&2
        if [[ "$mode" == miss-* ]]; then
            cmp "$test_dir/original.txt" "$test_dir/document.txt"
            echo "Linux GUI ($mode): original disk bytes unchanged" >&2
        fi
        exit 42
    fi
    exit "$comparison_status"
fi
