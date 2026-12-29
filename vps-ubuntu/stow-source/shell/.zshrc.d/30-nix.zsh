# Nix (rank-2 package manager on this VPS, escape hatch for flutter, etc.).
# Load the multi-user daemon profile when Nix is not on PATH yet, and put
# ~/.nix-profile/bin ahead of the Guix profile so Nix-installed tools win.
if ! command -v nix >/dev/null 2>&1; then
  for _nix_profile in \
    /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh \
    "$HOME/.nix-profile/etc/profile.d/nix.sh"; do
    if [[ -r "$_nix_profile" ]]; then
      . "$_nix_profile"
      break
    fi
  done
  unset _nix_profile
fi
if [[ -d "$HOME/.nix-profile/bin" ]]; then
  path=("$HOME/.nix-profile/bin" $path)
  export PATH
fi
