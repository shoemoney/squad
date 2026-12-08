#!/usr/bin/env bash
# polish.sh KIND BG COLSxROWS DIR TAG [KEY=VALUE...]
#   Walks the real TUI through the screens a design reviewer needs and saves one PNG per screen:
#   DIR/TAG--<screen>.png. KIND xterm|kitty. Extra KEY=VALUE pairs go to the terminal's environment
#   (NO_COLOR=1 for mono, SQUAD_THEME=light, ...). Screens come from two disposable rooms: the
#   `slow` fixture (streaming, debate, preflight, models, debug, too-small) and `server-500` (failure card).
set -euo pipefail
export DISPLAY=${DISPLAY:-:1}
kind=$1; bg=$2; size=$3; dir=$4; tag=$5; shift 5
cols=${size%x*}; rows=${size#*x}
here=$(cd "$(dirname "$0")" && pwd); mkdir -p "$dir"
if [[ $bg == light ]]; then fg='#000000'; bgc='#ffffff'; else fg='#e6e6e6'; bgc='#000000'; fi
pid=; wid=
open_room() { # scenario
  local title="r4e-$tag-$1"
  local clean
  clean=(env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG -u SQUAD_MOUSE "R4E_SCENARIO=$1" "R4E_CONFIRM_USD=${confirm:-100}" "R4E_DELAY_MS=${delay:-1000}" "R4E_BIN_DIR=${R4E_BIN_DIR:-}" "${extra[@]}")
  case $kind in
    xterm) "${clean[@]}" xterm -T "$title" -geometry "${cols}x${rows}" -fa Monospace -fs 11 -fg "$fg" -bg "$bgc" -e "$here/room.sh" & ;;
    kitty) "${clean[@]}" kitty --title "$title" -o initial_window_width="${cols}c" -o initial_window_height="${rows}c" -o remember_window_size=no \
             -o "foreground=$fg" -o "background=$bgc" -o confirm_os_window_close=0 "$here/room.sh" & ;;
  esac
  pid=$!
  wid=
  for _ in $(seq 100); do wid=$(xdotool search --name "^$title\$" 2>/dev/null | head -1 || true); [[ -n $wid ]] && break; sleep 0.2; done
  [[ -n $wid ]] || { echo "no window for $title" >&2; return 1; }
  xdotool windowfocus "$wid" 2>/dev/null || true
  sleep 5
}
close_room() {
  xdotool key ctrl+c; sleep 1.5
  if kill -0 "$pid" 2>/dev/null; then xdotool windowclose "$wid" 2>/dev/null || kill "$pid" 2>/dev/null || true; fi
  wait "$pid" 2>/dev/null || true
}
shot() { import -window "$wid" "$dir/$tag--$1.png"; }
type_() { xdotool type --delay 15 -- "$1"; }
# XTEST function keys never reach the terminals on this display, so panels open through the palette.
palette_run() { xdotool key ctrl+p; sleep 0.6; type_ "$1"; sleep 0.6; xdotool key Return; sleep 1; }
extra=("$@")

confirm=0.001; delay=4000
open_room slow
shot 01-first-run
type_ '@all Explain TCP slow start briefly'; xdotool key Return
sleep 1.8; shot 03-thinking
sleep 2.9; shot 03b-answers-arriving
sleep 8; shot 04-idle-after-replies
palette_run Focus; shot 04b-transcript-focused; palette_run Focus
palette_run Models; shot 05-models; xdotool key Escape; sleep 0.5
palette_run Debug; shot 06-debug; xdotool key Escape; sleep 0.5
type_ '@member0 @member1 $debate Compare designs @judge'; xdotool key Return
sleep 2; shot 07-preflight-confirm
xdotool key y
sleep 4; shot 08-debate-mid-round
sleep 25; xdotool key Escape; sleep 0.5; shot 09-debate-finished
type_ '@all $survey Why test software?'; xdotool key Return; sleep 2; xdotool key y
sleep 30; shot 10-contest-finished
if [[ $kind == xterm ]]; then xdotool windowsize --usehints "$wid" 50 14; else xdotool windowsize "$wid" 450 252; fi
sleep 2; shot 11-too-small
close_room
confirm=100; delay=1000

open_room server-500
type_ '@all hello there'; xdotool key Return
sleep 6; shot 12-failure-card
close_room
echo "$dir/$tag"
