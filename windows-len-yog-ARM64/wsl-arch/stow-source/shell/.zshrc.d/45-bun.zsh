# Bun (pacman, scripts/06-bun.sh): global packages land in ~/.bun/bin.
# Qwen Code's launcher is ~/.local/bin/qwen (scripts/07-qwen.sh), which runs
# before ~/.bun/bin on PATH because the node-shebang link there cannot run.
export BUN_INSTALL="$HOME/.bun"
if [[ -d "$BUN_INSTALL/bin" ]]; then
  path=($path "$BUN_INSTALL/bin")
  export PATH
fi
