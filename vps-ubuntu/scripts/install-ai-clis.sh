#!/usr/bin/env bash
# Install/update Grok CLI and Claude Code on this VPS (official native installers).
# Reproducible rebuild path — rerun to update.
#
# Claude Code: https://claude.ai/install.sh  (no Node required)
# Grok CLI:    https://x.ai/cli/unified/install.sh  (x86_64/aarch64, glibc)
#
# Installs as the invoking user into ~/.local/bin (claude) and ~/.grok (grok/agent/gork).
# Idempotent. Usage: ./install-ai-clis.sh [--dry-run] [--claude-only|--grok-only]
set -uo pipefail

DRY_RUN=0; DO_CLAUDE=1; DO_GROK=1
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    --claude-only) DO_GROK=0 ;;
    --grok-only) DO_CLAUDE=0 ;;
    -h|--help) echo "usage: $0 [--dry-run] [--claude-only|--grok-only]"; exit 0 ;;
    *) echo "unknown arg: $arg" >&2; exit 2 ;;
  esac
done

ok()  { printf '  %-34s OK    %s\n' "$1" "$2"; }
bad() { printf '  %-34s MISS  %s\n' "$1" "$2"; }
plan(){ printf '  %-34s PLAN  %s\n' "$1" "$2"; }

echo "=== [vps-ubuntu] AI CLIs (Claude Code + Grok) ==="
uname -ms

if (( DO_CLAUDE )); then
  if command -v claude >/dev/null 2>&1; then
    ok "claude (present)" "$(claude --version 2>&1 | head -1)"
  else
    bad "claude" "not on PATH"
  fi
fi
if (( DO_GROK )); then
  if command -v grok >/dev/null 2>&1; then
    ok "grok (present)" "$(grok --version 2>&1 | head -1)"
  else
    bad "grok" "not on PATH"
  fi
fi

if (( DRY_RUN )); then
  (( DO_CLAUDE )) && plan "claude" "curl -fsSL https://claude.ai/install.sh | bash"
  (( DO_GROK ))   && plan "grok"   "curl -fsSL https://x.ai/cli/unified/install.sh | bash"
  exit 0
fi

if (( DO_CLAUDE )); then
  echo "==> install/update Claude Code"
  curl -fsSL https://claude.ai/install.sh | bash
fi
if (( DO_GROK )); then
  echo "==> install/update Grok CLI"
  curl -fsSL https://x.ai/cli/unified/install.sh | bash
fi

echo
echo "=== verify ==="
export PATH="$HOME/.local/bin:$PATH"
command -v claude >/dev/null 2>&1 && ok "claude" "$(command -v claude)  $(claude --version 2>&1 | head -1)" || bad "claude" "not on PATH (open a new shell or: export PATH=\"\$HOME/.local/bin:\$PATH\")"
command -v grok   >/dev/null 2>&1 && ok "grok"   "$(command -v grok)  $(grok --version 2>&1 | head -1)"   || bad "grok"   "not on PATH"
echo
echo "Auth (interactive, once per account):"
echo "  claude        # then /login or follow the browser prompt"
echo "  grok          # browser sign-in; or set XAI_API_KEY for headless use"
