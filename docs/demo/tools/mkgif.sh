#!/bin/bash
# Usage: mkgif.sh in.mp4 start duration out.gif [width] [fps] [extra-vf]
set -euo pipefail
if [[ ${1:-} == --help ]]; then
    echo 'Usage: mkgif.sh in.mp4 start duration out.gif [width] [fps] [extra-vf]; needs ffmpeg and gifsicle'
    exit 0
fi
[[ $# -ge 4 ]] || { echo 'Usage: mkgif.sh in.mp4 start duration out.gif [width] [fps] [extra-vf]' >&2; exit 2; }
for tool in ffmpeg gifsicle; do
    command -v "$tool" >/dev/null 2>&1 || { echo "Missing $tool. Install ffmpeg and gifsicle, then retry." >&2; exit 2; }
done
in=$1; ss=$2; d=$3; out=$4; w=${5:-960}; fps=${6:-8}; extra=${7:-}
work=$(mktemp -d "${TMPDIR:-/tmp}/squad-gif.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
vf="fps=$fps,scale=$w:-1:flags=lanczos${extra:+,$extra}"
ffmpeg -loglevel error -y -ss "$ss" -t "$d" -i "$in" -vf "$vf,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" "$work/tmp.gif"
gifsicle -O3 --lossy=60 --colors 128 "$work/tmp.gif" -o "$out"
wc -c < "$out"
