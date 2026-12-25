#!/usr/bin/env bash
# 06-bun.sh: Bun JavaScript runtime on the Arch WSL box (run as root).
#
#   sudo bash <pack>/scripts/06-bun.sh
#
# Package-manager order (AGENTS.md): Guix first, native second. The pinned
# Guix (channels-lock.scm) has no `bun` package, so it comes from pacman
# (Arch Linux ARM `extra`, aarch64). Bun is the box's only JavaScript
# runtime: there is no Node.js on purpose. Updates with `pacman -Syu`.
# Idempotent.
set -euo pipefail
[[ "$(id -u)" -eq 0 ]] || { echo "run as root" >&2; exit 1; }

pacman -S --needed --noconfirm bun
bun --version
