#!/usr/bin/env bash
# Install/ensure the multi-user Nix daemon on this VPS (idempotent).
#
# Nix is the fleet rank-2 package manager / escape hatch (flutter, etc. live
# in a flake, not in Guix). The `nix` client binary comes from the Guix
# manifest; this script wires the multi-user daemon + nixbld users.
#
# Usage: sudo bash vps-ubuntu/scripts/install-nix.sh [--dry-run]
set -euo pipefail
DRY_RUN=0
for arg in "$@"; do
  case "$arg" in --dry-run) DRY_RUN=1 ;; -h|--help) echo "usage: $0 [--dry-run]"; exit 0 ;; *) echo "unknown arg: $arg" >&2; exit 2 ;; esac
done
ok()  { printf '  %-40s OK    %s\n' "$1" "$2"; }
bad() { printf '  %-40s MISS  %s\n' "$1" "$2"; }
plan(){ printf '  %-40s PLAN  %s\n' "$1" "$2"; }

echo "=== [vps-ubuntu] Nix (multi-user daemon) ==="
if systemctl is-active --quiet nix-daemon 2>/dev/null; then
  ok "nix-daemon" "active ($(command -v nix || echo /nix/var/nix/profiles/default/bin/nix) $(nix --version 2>/dev/null | head -1 || true))"
  exit 0
fi
bad "nix-daemon" "not active"
if (( DRY_RUN )); then
  plan "install" "official multi-user installer (nixos.org/nix/install --daemon --yes)"
  exit 0
fi
[[ "$(id -u)" -eq 0 ]] || { echo "run as root: sudo bash $0" >&2; exit 1; }

# Prefer the Guix-provided nix client as the seed if present.
export PATH="/root/.guix-profile/bin:/var/guix/profiles/per-user/root/current-guix/bin:$PATH"

work="$(mktemp -d /tmp/nix-install.XXXXXX)"
trap 'rm -rf "$work"' EXIT
curl -fsSL -o "$work/install" https://nixos.org/nix/install
sh "$work/install" --daemon --yes

conf=/etc/nix/nix.conf
mkdir -p /etc/nix
add() { grep -qxF "$1" "$conf" 2>/dev/null || echo "$1" >> "$conf"; }
add 'experimental-features = nix-command flakes'
add 'max-jobs = auto'
add 'trusted-users = root @wheel'
systemctl enable --now nix-daemon
systemctl restart nix-daemon
systemctl is-active nix-daemon
/nix/var/nix/profiles/default/bin/nix --version
echo "Done. Open a new shell (or source /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh)."
