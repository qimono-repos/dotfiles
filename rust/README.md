# Rust utilities

Two small programs for the fleet. They have no dependencies and need no runtime:
build once, copy one file.

| Utility | What it does | Runs on |
|---|---|---|
| [`card-check`](card-check/src/lib.rs) | finds the real size of an SD card and puts your data back | Linux; the demo runs anywhere |
| [`git-pq-check`](git-pq-check/src/lib.rs) | checks that Git here speaks post-quantum only, and changes nothing | Linux, macOS, Windows |

```sh
cd rust
cargo run -p card-check -- --demo        # a pretend counterfeit card, no hardware
cargo run -p git-pq-check
cargo doc --open --no-deps               # the documentation
cargo test                               # the examples in it run too
```

A real card needs `sudo`, so build first:

```sh
cargo build --release
sudo target/release/card-check /dev/sdX
```

## From Babashka

Both print EDN with `--edn`, so a Lisp script gets data and parses no text:

```clojure
(require '[babashka.process :refer [sh]] '[clojure.edn :as edn])
(-> (sh "rust/target/release/card-check" "--demo" "--edn") :out edn/read-string :verdict)
;; => :wraps
```

## Why Rust here

- **`card-check`** writes to raw disks. The compiler forbids `unsafe`, errors cannot be
  ignored by accident, and a pretend card tests what no real card could safely test.
- **`git-pq-check`** is one program for three systems. The same rules live in a Bash and a
  PowerShell script, and a test here fails if their lists of safe Git versions differ.

The Bash and PowerShell scripts stay. They install and configure, which is what shells do
well.

## What the card test found in our script

`scripts/sd-real-capacity.sh` tests one block at a time: write it, read it back. A
counterfeit card that wraps around passes that test at any size, because the data really
was written, on top of an earlier block. See the test
`a_card_that_wraps_fools_the_simple_check_and_not_this_one`. The script also leaves its test
data on the card. For measuring, prefer `card-check`; for the final word, `f3probe`.
