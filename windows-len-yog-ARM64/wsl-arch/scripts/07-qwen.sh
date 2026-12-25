#!/usr/bin/env bash
# 07-qwen.sh: Qwen Code CLI on Bun (run as the dev user, NOT root).
#
#   bash <pack>/scripts/07-qwen.sh            # pinned version below
#   QWEN_VERSION=latest bash .../07-qwen.sh   # deliberate update
#
# Source: the official npm package @qwen-code/qwen-code (QwenLM). Never a
# third-party `curl | bash` installer (setup-qwen.com and the like are not
# Qwen's).
#
# The package's bin (cli-entry.js) starts with `#!/usr/bin/env node`, and the
# box has no Node, only Bun (06-bun.sh). The entry supports Bun, so
# ~/.local/bin/qwen (first on PATH, see .zshrc) runs it with bun.
# Idempotent.
set -euo pipefail
[[ "$(id -u)" -ne 0 ]] || { echo "run as the dev user, not root" >&2; exit 1; }
command -v bun >/dev/null || { echo "bun missing: run 06-bun.sh first" >&2; exit 1; }

QWEN_VERSION="${QWEN_VERSION:-0.31.1}"
export BUN_INSTALL="${BUN_INSTALL:-$HOME/.bun}"

echo "[1/2] bun add -g @qwen-code/qwen-code@$QWEN_VERSION"
bun add -g "@qwen-code/qwen-code@$QWEN_VERSION"

entry="$BUN_INSTALL/install/global/node_modules/@qwen-code/qwen-code/cli-entry.js"
[[ -f "$entry" ]] || { echo "entry not found: $entry" >&2; exit 1; }

echo "[2/2] ~/.local/bin/qwen wrapper (runs the CLI with bun)"
mkdir -p "$HOME/.local/bin"
cat > "$HOME/.local/bin/qwen" <<'EOF'
#!/usr/bin/env bash
# Written by wsl-arch/scripts/07-qwen.sh: Qwen Code on Bun (no Node here).
exec bun "${BUN_INSTALL:-$HOME/.bun}/install/global/node_modules/@qwen-code/qwen-code/cli-entry.js" "$@"
EOF
chmod +x "$HOME/.local/bin/qwen"

echo "    qwen $("$HOME/.local/bin/qwen" --version)"
echo "done. Run: qwen   (first run: sign in or set an API key)"
