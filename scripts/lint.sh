#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --no-deps -- -D warnings -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro
cargo machete
npx --yes jscpd@5.5.0 --format rust,c --min-lines 20 --min-tokens 100 --threshold 0 src crates
cargo deny --locked check
