#!/usr/bin/env bash
# bootstrap.sh: build or refresh the wsl-arch box from inside Linux.
#
#   bash <pack>/scripts/bootstrap.sh [--user NAME] [STEP...]
#
#   bash scripts/bootstrap.sh            # every step, 01..08, in order
#   bash scripts/bootstrap.sh 06 07      # only Bun + Qwen Code
#
# The Linux-side twin of ../install-wsl-arch.ps1: that one creates the distro
# from Windows, this one runs the same steps in a box that already exists.
# Run it as the dev user (root steps go through sudo; asks for the password
# once if sudo needs one) or as root (user steps go through runuser).
# Every step is idempotent.
#
#   01-base.sh          root  pacman base, user, locale, sealed wsl.conf
#   02-guix.sh          root  GNU Guix + guix-daemon
#   03-nix.sh           root  multi-user Nix + flakes
#   04-box64-binfmt.sh  root  x86_64 ELF -> box64 (Android SDK binaries)
#   05-dev-profile.sh   user  pinned Guix profile, Nix devShell, stow, LazyVim
#   06-bun.sh           root  Bun (pacman: Guix has no bun)
#   07-qwen.sh          user  Qwen Code CLI on Bun
#   08-opencode.sh      root  OpenCode CLI (pacman: Guix has no opencode)
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
user="${SUDO_USER:-$(id -un)}"
[[ "$user" != root ]] || user=qi

steps=()
while (($#)); do
  case "$1" in
    --user) user="$2"; shift 2 ;;
    -h|--help) sed -n '2,22p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    [0-9][0-9]) steps+=("$1"); shift ;;
    *) echo "unknown argument: $1 (see --help)" >&2; exit 2 ;;
  esac
done
((${#steps[@]})) || steps=(01 02 03 04 05 06 07 08)

declare -A as=([01]=root [02]=root [03]=root [04]=root [05]=user [06]=root [07]=user [08]=root)

as_root() {
  if [[ "$(id -u)" -eq 0 ]]; then "$@"; else sudo "$@"; fi
}
as_user() {
  if [[ "$(id -u)" -eq 0 ]]; then
    runuser -u "$user" -- env HOME="$(getent passwd "$user" | cut -d: -f6)" "$@"
  else
    [[ "$(id -un)" == "$user" ]] || { echo "user steps must run as $user" >&2; exit 1; }
    "$@"
  fi
}

for n in "${steps[@]}"; do
  script=("$here/$n"-*.sh)
  [[ -f "${script[0]}" ]] || { echo "no script for step $n" >&2; exit 2; }
  [[ -n "${as[$n]:-}" ]] || { echo "step $n has no runner (edit bootstrap.sh)" >&2; exit 2; }
  echo "==> $(basename "${script[0]}") (${as[$n]})"
  if [[ "${as[$n]}" == root ]]; then
    as_root bash "${script[0]}" "$user"
  else
    as_user bash "${script[0]}"
  fi
done
echo "bootstrap done: ${steps[*]}"
