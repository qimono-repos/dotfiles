# Nix (rank-2 package manager on this VPS, installed via Guix) for zsh.
# Load the multi-user daemon profile when nix is not on PATH yet.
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
