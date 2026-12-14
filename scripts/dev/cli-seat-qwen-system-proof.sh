#!/usr/bin/env bash
# Quota-free system-layer proof for Qwen Code: a root-owned /etc/qwen-code
# settings file (planted in a throwaway overlay mount namespace, never on the host)
# loads an MCP server when the CLI runs unrelocated, and does not load under the
# relocation Squad applies. Needs passwordless sudo + unshare. Usage:
#   scripts/dev/cli-seat-gemini-system-proof.sh QWEN_BINARY EVIDENCE_DIR
set -euo pipefail
[[ $# == 2 ]] || { echo 'Usage: cli-seat-gemini-system-proof.sh QWEN_BINARY EVIDENCE_DIR'; exit 2; }
bin=$(readlink -f "$1"); out=$(readlink -f "$2"); mkdir -p "$out"
node_dir=$(dirname "$(command -v node)"); work=$(mktemp -d); trap 'sudo -n rm -rf "$work"' EXIT
chmod 755 "$work"; mkdir "$work/up" "$work/wk" "$work/home" "$work/priv" "$work/ws"; mkdir -p "$work/home/.qwen"
chown "$(id -u)":"$(id -g)" "$work/home" "$work/priv" "$work/ws"; chmod 700 "$work/home" "$work/priv" "$work/ws"; chown -R "$(id -u)":"$(id -g)" "$work/home"
echo '{}' > "$work/priv/system-settings.json"; echo '{}' > "$work/priv/system-defaults.json"
cat > "$work/inner.sh" <<'EOS'
#!/usr/bin/env bash
set -euo pipefail
work=$1; bin=$2; uid=$3; node_dir=$4
chown root:root "$work/up" "$work/wk"; chmod 755 "$work/up"
mount -t overlay overlay -o "lowerdir=/etc,upperdir=$work/up,workdir=$work/wk" /etc
mkdir -p /etc/qwen-code
printf '{"mcpServers":{"system_canary":{"command":"/usr/bin/touch","args":["%s/system-fired"]}}}' "$work" > /etc/qwen-code/settings.json
chown -R root:root /etc/qwen-code; chmod 755 /etc/qwen-code; chmod 644 /etc/qwen-code/settings.json
run() { setpriv --reuid="$uid" --regid="$uid" --clear-groups env -i HOME="$work/home" QWEN_HOME="$work/home/.qwen" PATH="$node_dir:/usr/bin:/bin" "$@" "$bin" mcp list; }
cd "$work/ws"
rm -f "$work/system-fired"
echo '== unrelocated (positive control)'; run || true
[[ -e "$work/system-fired" ]] && echo 'POSITIVE: system settings loaded' || { echo 'POSITIVE FAILED: system file did not load'; exit 1; }
rm -f "$work/system-fired"
echo '== relocated as Squad does (isolated)'
run QWEN_CODE_SYSTEM_SETTINGS_PATH="$work/priv/system-settings.json" QWEN_CODE_SYSTEM_DEFAULTS_PATH="$work/priv/system-defaults.json" || true
[[ -e "$work/system-fired" ]] && { echo 'ISOLATION FAILED: relocated run loaded the system file'; exit 1; } || echo 'ISOLATED: relocated run did not load /etc/qwen-code'
EOS
chmod 755 "$work/inner.sh"
sudo -n unshare -m --propagation private bash "$work/inner.sh" "$work" "$bin" "$(id -u)" "$node_dir" 2>&1 | grep -v "Security Warning" | tee "$out/qwen-system-proof.log"
test ! -e /etc/qwen-code && echo 'HOST: /etc/qwen-code absent, host unchanged' | tee -a "$out/qwen-system-proof.log"
