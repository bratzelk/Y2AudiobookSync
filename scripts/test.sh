#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo test --locked -p audiobookshelf --features reborn-media/build-media -- --include-ignored
cargo test --locked -p reborn-ui audiobookshelf
cargo test --locked -p reborn-platform audiobookshelf
