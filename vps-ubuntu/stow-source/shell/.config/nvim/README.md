# Neovim (LazyVim) — VPS

LazyVim starter layout, mirroring the fleet packs. On first `nvim` launch
lazy.nvim bootstraps itself and installs plugins (needs network). The plugin
data lives under `~/.local/share/nvim/` (not in this repo).

Headless first sync (no interactive prompts): `nvim --headless "+Lazy! sync" +qa`
