#!/usr/bin/env bash
# Erase the old main and master branches that trunk replaced (2026-12-26).
#
#   bash scripts/erase-dead-branches.sh --dry-run   show the plan
#   bash scripts/erase-dead-branches.sh             erase
#
# Needs the GitHub command line, signed in as the owner: gh auth login
# Bash and not Lisp (FUNDAMENTO P1): a one-time wrapper around five gh calls.
# Safe to run again: a branch that is already gone is skipped.
#
# To add a branch, first check that trunk has its work:
#   git rev-list --count origin/trunk..origin/main    must say 0
# If it does not, save it as archive/<branch> and add it to the case below.
set -u
OWNER="qimono-repos"
BRANCHES="dotfiles/main mit-prox-rd/main mit-x-pro-wiki/main qu/main qu/master"
DRY=0
case "${1:-}" in
  "") ;;
  --dry-run) DRY=1 ;;
  *) echo "usage: $0 [--dry-run]" >&2; exit 2 ;;
esac
gh auth status >/dev/null 2>&1 || { echo "error: run gh auth login first" >&2; exit 1; }

failed=0
for b in $BRANCHES; do
  repo="${b%/*}"; branch="${b#*/}"; api="repos/$OWNER/$repo"
  default=$(gh api "$api" --jq .default_branch 2>/dev/null)
  if [ "$default" != "trunk" ]; then
    echo "KEEP   $b: the default branch is '${default:-unknown}', not trunk"; failed=1; continue
  fi
  sha=$(gh api "$api/git/ref/heads/$branch" --jq .object.sha 2>/dev/null) || { echo "GONE   $b"; continue; }
  case "$repo" in
    qu) # has work that never reached trunk: only erase it if the archive matches
      saved=$(gh api "$api/git/ref/heads/archive/$branch" --jq .object.sha 2>/dev/null)
      if [ "$saved" != "$sha" ]; then
        echo "KEEP   $b: archive/$branch does not match it"; failed=1; continue
      fi ;;
  esac
  if [ $DRY = 1 ]; then echo "WOULD ERASE $b ($sha)"; continue; fi
  if gh api -X DELETE "$api/git/refs/heads/$branch" >/dev/null; then
    echo "ERASED $b (was $sha)"
  else
    echo "FAILED $b"; failed=1
  fi
done
exit $failed
