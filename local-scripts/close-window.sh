#!/usr/bin/env bash
# Closes the real viewer's window from outside, as a taskbar's Close
# does, with a new profile drawn and not saved, and says whether the
# window asked first and whether "Close the window" then closed it.
#
#   local-scripts/close-window.sh <viewer binary> <visible|minimised|covered> <out dir>
#
# X11 only, on a display of its own. Needs Xvfb, openbox, xdotool,
# wmctrl, xmessage (x11-utils), ImageMagick, libxkbcommon-x11-0 and
# Mesa's software Vulkan (mesa-vulkan-drivers). Pictures go to the out
# dir, which also stands in for the home directory. The two presses are
# by position in a 1280x800 window: if a label or the question's
# wording changes, look at the pictures before believing "still open".
set -euo pipefail

viewer=$1 how=$2 out=$3
mkdir -p "$out/home"
unset WAYLAND_DISPLAY
export HOME=$out/home XDG_CONFIG_HOME=$out/home/config
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}

started=()
trap 'kill "${started[@]}" 2>/dev/null || true' EXIT

# Xvfb picks a free display and names it.
Xvfb -displayfd 3 -screen 0 1400x900x24 3>"$out/display" >/dev/null 2>&1 &
started+=($!)
sleep 1
DISPLAY=:$(cat "$out/display")
export DISPLAY
openbox >/dev/null 2>&1 &
started+=($!)
sleep 1
"$viewer" >"$out/viewer.log" 2>&1 &
pid=$!
started+=("$pid")

window=
for _ in $(seq 40); do
    window=$(xdotool search --pid "$pid" --onlyvisible 2>/dev/null | tail -1 || true)
    [ -n "$window" ] && break
    sleep 0.5
done
[ -n "$window" ] || { echo "no window; see $out/viewer.log" >&2; exit 2; }
sleep 5

press() { xdotool mousemove --window "$window" "$1" "$2" sleep 0.4 click 1; }
xdotool windowactivate --sync "$window"
press 24 70 # Add
sleep 1
press 60 95 # New profile
sleep 2
import -window root "$out/1-drawn.png"

case $how in
visible) ;;
minimised) xdotool windowminimize "$window" ;;
covered)
    xmessage -geometry 1400x900+0+0 cover &
    started+=($!)
    ;;
*) echo "visible, minimised or covered, not $how" >&2; exit 2 ;;
esac
sleep 2

wmctrl -i -c "$window"
sleep 5
import -window root "$out/2-closed-from-outside.png"
if ! kill -0 "$pid" 2>/dev/null; then
    echo "$how: CLOSED WITHOUT ASKING"
    exit 1
fi
echo "$how: still open, so it asked"

press 80 165 # Close the window
sleep 4
import -window root "$out/3-yes.png"
if kill -0 "$pid" 2>/dev/null; then
    echo "$how: still open after the press (see 3-yes.png)"
    exit 1
fi
echo "$how: closed on its button"
