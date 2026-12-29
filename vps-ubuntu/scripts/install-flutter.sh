#!/usr/bin/env bash
# Install/update Flutter on this VPS through Nix (rank-2 package manager).
# Guix has no flutter package; the WSL-Arch pack uses the same Nix escape hatch.
#
# Usage: bash vps-ubuntu/scripts/install-flutter.sh [--dry-run]
set -euo pipefail
DRY_RUN=0
for arg in "$@"; do
  case "$arg" in --dry-run) DRY_RUN=1 ;; -h|--help) echo "usage: $0 [--dry-run]"; exit 0 ;; *) echo "unknown arg: $arg" >&2; exit 2 ;; esac
done

echo "=== [vps-ubuntu] Flutter (via Nix) ==="
if [[ -r /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh ]]; then
  . /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh
fi
command -v nix >/dev/null 2>&1 || { echo "nix is missing; run scripts/install-nix.sh first." >&2; exit 1; }
systemctl is-active --quiet nix-daemon || { echo "nix-daemon is not active; run scripts/install-nix.sh first." >&2; exit 1; }

if [[ -x "$HOME/.nix-profile/bin/flutter" ]]; then
  echo "  present: $("$HOME/.nix-profile/bin/flutter" --version 2>/dev/null | head -1)"
else
  echo "  MISS: flutter not in ~/.nix-profile/bin"
fi
if (( DRY_RUN )); then
  echo "  PLAN: nix profile install nixpkgs#flutter"
  exit 0
fi

nix profile install nixpkgs#flutter
echo "  verify: $("$HOME/.nix-profile/bin/flutter" --version 2>/dev/null | head -1)"
echo
echo "Flutter is on PATH via 30-nix.zsh (source it or open a new shell)."
echo "Headless VPS: no Android SDK/emulator; use for Dart/Flutter tooling, analysis, tests."
