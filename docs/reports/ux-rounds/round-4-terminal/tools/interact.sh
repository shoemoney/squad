#!/usr/bin/env bash
# interact.sh KIND BG MODE LABEL [KEY=VALUE...]
#   KIND xterm|kitty   BG light|dark   MODE multiline|mouse|clipboard
# Drives a real terminal on $DISPLAY with xdotool (XTEST, so the terminal sees genuine key and
# pointer events), captures PNGs into shots/ and facts into evidence/LABEL.txt.
set -euo pipefail
export DISPLAY=${DISPLAY:-:1}
kind=$1; bg=$2; mode=$3; label=$4; shift 4
extras="$*"
here=$(cd "$(dirname "$0")" && pwd); repo=$(git rev-parse --show-toplevel)
base="$repo/docs/reports/ux-rounds/round-4-terminal"; out="$base/shots"; facts="$base/facts"; mkdir -p "$out" "$facts"
log="$facts/$label.txt"; : > "$log"
say() { echo "$*" | tee -a "$log"; }
if [[ $bg == light ]]; then fg='#000000'; bgc='#ffffff'; else fg='#e6e6e6'; bgc='#000000'; fi
title="r4e-$label"
clean=(env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG -u SQUAD_MOUSE -u SSH_TTY -u SSH_CONNECTION "$@")
case $kind in
  xterm) "${clean[@]}" xterm -T "$title" -geometry 100x30 -fa Monospace -fs 11 -fg "$fg" -bg "$bgc" -e "$here/room.sh" & ;;
  kitty) "${clean[@]}" kitty --title "$title" -o initial_window_width=100c -o initial_window_height=30c -o remember_window_size=no \
           -o "foreground=$fg" -o "background=$bgc" -o confirm_os_window_close=0 "$here/room.sh" & ;;
esac
pid=$!
for _ in $(seq 100); do wid=$(xdotool search --name "^$title\$" 2>/dev/null | head -1 || true); [[ -n ${wid:-} ]] && break; sleep 0.2; done
[[ -n ${wid:-} ]] || { echo "no window" >&2; exit 1; }
xdotool windowfocus "$wid" 2>/dev/null || true
sleep 5
shot() { import -window "$wid" "$out/$label--$1.png"; say "shot: $label--$1.png ($2)"; }
type_() { xdotool type --delay 45 -- "$1"; }
geom() { xdotool getwindowgeometry "$wid" | tr '\n' ' '; }
palette_run() { xdotool key ctrl+p; sleep 0.6; type_ "$1"; sleep 0.6; xdotool key Return; sleep 1; }
case $mode in
multiline)
  type_ 'first line of a draft'; xdotool key ctrl+j
  type_ 'second line, a little longer than the first'; xdotool key ctrl+j
  type_ 'third'; xdotool key ctrl+j; type_ 'fourth line ends here'
  sleep 1; shot D-multiline "four-line draft, caret at end"
  xdotool key ctrl+a; sleep 1; shot E-selected "Ctrl+A selects the whole multi-line draft"
  if [[ $kind == xterm ]]; then
    xdotool windowsize --usehints "$wid" 60 18; sleep 2; shot F-small-60x18 "shrunk to 60x18 with the selection intact"
    xdotool windowsize --usehints "$wid" 100 30; sleep 2; shot G-restored "grown back to 100x30"
  else
    xdotool windowsize "$wid" 540 324; sleep 2; shot F-small-60x18 "shrunk to about 60x18"
    xdotool windowsize "$wid" 900 540; sleep 2; shot G-restored "grown back to 100x30"
  fi
  xdotool key ctrl+c ;;
mouse)
  sentinel="NATIVE-SELECT-SENTINEL-4417"
  type_ "@member0 $sentinel"; xdotool key Return; sleep 4
  shot H-before-drag "after sending the sentinel message"
  xclip -selection primary -i < /dev/null
  eval "$(xdotool getwindowgeometry --shell "$wid")"
  x1=$((X+22*9+4)); y1=$((Y+3*18+9)); x2=$((X+60*9)); y2=$((Y+5*18+9))
  drag() { xdotool mousemove "$x1" "$y1" mousedown 1; sleep 0.3; xdotool mousemove "$x2" "$y2"; sleep 0.3; xdotool mouseup 1; sleep 1; }
  drag
  got=$(xclip -o -selection primary 2>/dev/null || true)
  say "env [${extras:-none}] plain drag: primary selection = [${got:0:100}]"
  shot I-after-drag "after a plain pointer drag across the transcript"
  xclip -selection primary -i < /dev/null
  xdotool keydown shift; drag; xdotool keyup shift
  got=$(xclip -o -selection primary 2>/dev/null || true)
  say "env [${extras:-none}] Shift+drag: primary selection = [${got:0:100}]"
  shot I2-after-shift-drag "after Shift+drag (the terminal's own selection override)"
  xdotool key ctrl+c ;;
clipboard)
  # Only member replies can be focused and copied, and the fixture's reply text is synthetic and fixed:
  # that string is the sentinel. The host clipboard is loaded with a different marker first.
  sentinel="SOURCE_fixture/member0"
  printf 'STALE-CLIPBOARD-MARKER' | xclip -selection clipboard -i
  say "clipboard before: [$(xclip -o -selection clipboard)]"
  type_ "@member0 hello"; xdotool key Return; sleep 4
  palette_run Focus; xdotool key Up; sleep 1
  shot J-focused "the member0 reply focused (heavy bar marks the transcript) before Ctrl+Y"
  xdotool key ctrl+y; sleep 2
  shot K-copied "after Ctrl+Y: the notice says delivery is not confirmed"
  got=$(xclip -o -selection clipboard 2>/dev/null || true)
  say "env [${extras:-none}]"; say "host clipboard after Ctrl+Y = [${got:0:200}]"
  [[ $got == *"$sentinel"* ]] && say "RESULT: sentinel arrived on the host clipboard" || say "RESULT: sentinel did NOT arrive on the host clipboard"
  xdotool key ctrl+c ;;
esac
sleep 1.5
kill -0 $pid 2>/dev/null && { xdotool windowclose "$wid" 2>/dev/null || kill $pid; }
wait $pid 2>/dev/null || true
