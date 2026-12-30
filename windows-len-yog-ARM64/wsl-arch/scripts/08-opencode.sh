#!/usr/bin/env bash
# 08-opencode.sh: OpenCode CLI on the Arch WSL box (run as root).
#
#   sudo bash <pack>/scripts/08-opencode.sh
#
# Package-manager order (AGENTS.md): Guix first, native second. The pinned
# Guix (channels-lock.scm) has no `opencode` package, so it comes from pacman
# (Arch Linux ARM `extra`, signed, native aarch64 binary). The fleet's
# scripts/install-opencode.sh (Bun, npm package opencode-ai) is not used here:
# do not install both. Updates with `pacman -Syu`, not `opencode upgrade`.
# Idempotent.
set -euo pipefail
[[ "$(id -u)" -eq 0 ]] || { echo "run as root" >&2; exit 1; }

pacman -S --needed --noconfirm opencode
pacman -Q opencode
