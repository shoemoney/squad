#!/usr/bin/env bash
# shoot.sh KIND BG LABEL [KEY=VALUE...]
#   KIND: xterm | xterm256 | xterm-silent (never answers OSC 11) | kitty     BG: light | dark
# Opens a real terminal on $DISPLAY running the offline room, types a Survey, and captures
# the window after startup (A), mid-run (B) and finished (C). Keys go through XTEST (xdotool key/type).
# Caller variables NO_COLOR/COLORTERM/SQUAD_THEME/COLORFGBG are removed first; KEY=VALUE pairs add them back.
set -euo pipefail
export DISPLAY=${DISPLAY:-:1}
kind=$1; bg=$2; label=$3; shift 3
repo=$(git rev-parse --show-toplevel)
out="$repo/docs/reports/ux-rounds/round-4-terminal/shots"
mkdir -p "$out"
if [[ $bg == light ]]; then fg='#000000'; bgc='#ffffff'; else fg='#e6e6e6'; bgc='#000000'; fi
title="r4e-$label"
clean=(env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG "$@")
room=("$repo/scripts/offline-room.sh" --run --scenario happy)
case $kind in
  xterm)    "${clean[@]}" xterm -T "$title" -geometry 100x30 -fa Monospace -fs 11 -fg "$fg" -bg "$bgc" -e "${room[@]}" & ;;
  xterm-silent) "${clean[@]}" xterm -xrm 'XTerm*allowColorOps: false' -T "$title" -geometry 100x30 -fa Monospace -fs 11 -fg "$fg" -bg "$bgc" -e "${room[@]}" & ;;
  xterm256) "${clean[@]}" xterm -tn xterm-256color -T "$title" -geometry 100x30 -fa Monospace -fs 11 -fg "$fg" -bg "$bgc" -e "${room[@]}" & ;;
  kitty)    "${clean[@]}" kitty --title "$title" -o initial_window_width=100c -o initial_window_height=30c -o remember_window_size=no \
              -o "foreground=$fg" -o "background=$bgc" -o confirm_os_window_close=0 "${room[@]}" & ;;
esac
pid=$!
wid=
for _ in $(seq 100); do
  wid=$(xdotool search --name "^$title\$" 2>/dev/null | head -1 || true)
  [[ -n $wid ]] && break
  sleep 0.2
done
[[ -n $wid ]] || { echo "no window for $title" >&2; kill $pid 2>/dev/null; exit 1; }
xdotool windowfocus "$wid" 2>/dev/null || true
sleep 5
import -window "$wid" "$out/$label--A-start.png"
xdotool type --delay 20 '@all $survey Why test software?'
xdotool key Return
sleep 3
import -window "$wid" "$out/$label--B-running.png"
sleep 12
import -window "$wid" "$out/$label--C-done.png"
xdotool key ctrl+c
sleep 2
if kill -0 $pid 2>/dev/null; then xdotool windowclose "$wid" 2>/dev/null || kill $pid; fi
wait $pid 2>/dev/null || true
echo "$out/$label"
