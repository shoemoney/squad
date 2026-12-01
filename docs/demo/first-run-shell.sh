#!/usr/bin/env bash
# Source this from a bash shell (do not execute it) to get the disposable first-run world that
# docs/demo/first-run.tape films:
#
#   . docs/demo/first-run-shell.sh && clear
#
# - the fixture provider, scenario `first-run-showcase` (docs/offline-fixture.md): loopback, synthetic
#   answers, no network, no real key, no spend, with the catalog endpoints (SQUAD_TEST_CATALOG_*)
#   pointed at it so the model list is fetched for real;
# - an empty home directory (FIRST_RUN_HOME, default /home/you) so nothing from the real account
#   can reach the screen, and a clean PATH;
# - a `curl` that serves this checkout's real install.sh and a release archive built from this
#   checkout (docs/demo/record-first-run.sh prepares it). It answers nothing else.
# Nothing is published or installed anywhere outside FIRST_RUN_HOME. Leaving the shell stops the
# provider and empties FIRST_RUN_HOME.

FR_REPO=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
FR_HOME=${FIRST_RUN_HOME:-/home/you}
FR_RELEASE=${FIRST_RUN_RELEASE:?set FIRST_RUN_RELEASE to the prepared release directory}
FR_ROOT=$(mktemp -d)
for name in $(compgen -e | grep -E '^(SQUAD_|OPENROUTER_)'); do unset "$name"; done
unset NO_COLOR

"$FR_REPO/target/debug/examples/mock_openrouter" --scenario first-run-showcase \
    --delay-ms "${FIRST_RUN_CHECK_MS:-520}" > "$FR_ROOT/environment" &
FR_PROVIDER=$!
disown "$FR_PROVIDER" 2>/dev/null
for _ in $(seq 1 200); do
    [[ $(tail -n 1 "$FR_ROOT/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]] && break
    sleep 0.05
done
FR_BASE=$(sed -n "s/^export OPENROUTER_BASE_URL='\(.*\)'/\1/p" "$FR_ROOT/environment")
FR_VERSION=$("$FR_REPO/target/debug/squad" --version | awk '{print $2}')

mkdir -p "$FR_ROOT/shim" "$FR_HOME"
find "$FR_HOME" -mindepth 1 -delete
mkdir -p "$FR_HOME/.local/bin" "$FR_HOME/work"
cat > "$FR_ROOT/shim/curl" <<SHIM
#!/usr/bin/env bash
# Stand-in for the network in the recording: the real install.sh and the locally built release.
url=; out=; fmt=
while [ \$# -gt 0 ]; do
  case "\$1" in -o) out=\$2; shift ;; -w) fmt=\$2; shift ;; http*) url=\$1 ;; esac
  shift
done
case "\$url" in
  https://raw.githubusercontent.com/shoemoney/squad/main/install.sh) cat '$FR_REPO/install.sh' ;;
  https://github.com/shoemoney/squad/releases/latest)
    [ -n "\$fmt" ] && printf 'https://github.com/shoemoney/squad/releases/tag/v$FR_VERSION' ;;
  https://github.com/shoemoney/squad/releases/download/v$FR_VERSION/*)
    sleep 1.2; cp "$FR_RELEASE/\${url##*/}" "\$out" ;;
  *) echo "curl: this recording has no network (\$url)" >&2; exit 7 ;;
esac
SHIM
chmod +x "$FR_ROOT/shim/curl"

export HOME="$FR_HOME"
export PATH="$FR_ROOT/shim:$FR_HOME/.local/bin:/usr/local/bin:/usr/bin:/bin"
export TERM=xterm-256color COLORTERM=truecolor SQUAD_THEME=dark SQUAD_ROUNDS=1
export OPENROUTER_BASE_URL="$FR_BASE"
export SQUAD_TEST_CATALOG_MODELS_URL="${FR_BASE}models"
export SQUAD_TEST_CATALOG_HINTS_URL="${FR_BASE%api/v1/}catalog.json"
# shellcheck disable=SC2064
trap "kill $FR_PROVIDER 2>/dev/null; rm -rf -- '$FR_ROOT'; find '$FR_HOME' -mindepth 1 -delete" EXIT
cd -- "$FR_HOME/work" || return
