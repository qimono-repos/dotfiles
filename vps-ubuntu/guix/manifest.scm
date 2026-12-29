;; Complete, intentionally conservative VPS profile.
;; Applied as a full profile generation: keep every desired package here.
;; Only use package names verified as package specifications.
(specifications->manifest
 (list
  ;; Daily CLI and dotfiles
  "git"
  "neovim"
  "emacs"
  "ripgrep"
  "fd"
  "fzf"
  "tree"
  "htop"
  "jq"
  "yq"
  "tmux"
  "stow"
  "zsh"
  ;; Clojure + JVM (babashka for scripts, clojure/clojure-tools for full dev)
  "babashka"
  "clojure"
  "clojure-tools"
  "openjdk"
  ;; GitHub workflow CLI
  "github-cli"
  ;; Python (Guix owns python/uv; qiskit lives in the uv-managed quantum-workspace)
  "python@3.12"
  "uv"
  ;; Build and application tooling
  "gradle"
  "pkg-config"
  "openssl"
  "zlib"
  "make"
  "gcc-toolchain"
  ;; Second package manager (Nix) — escape hatch, installed/owned by Guix
  "nix"
  ;; Useful inspection / archive tools
  "file"
  "unzip"
  "xz"
  "which"
  "curl"
  "wget"
  "nss-certs"
  "glibc-locales"))
