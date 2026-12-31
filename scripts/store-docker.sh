#!/bin/sh
# Point Y2_SDK at a Y2Linux SDK checkout. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
sdk=${Y2_SDK:-"$PWD/../Y2Linux/sdk"}
test -f "$sdk/y2app" || { echo "Set Y2_SDK to the folder containing y2app"; exit 1; }
mkdir -p out/store
docker run --rm -v "$PWD:/repo:ro" -v "$sdk:/sdk:ro" -v "$PWD/out/store:/out" \
    debian:bookworm-slim sh -ec '
      apt-get update -qq
      apt-get install -y --no-install-recommends ca-certificates gcc libc6-dev clang-14 clang-tidy-14 clang-format-14 cppcheck shellcheck python3 python3-mutagen gcc-arm-linux-gnueabihf libc6-dev-armhf-cross openssl libcurl4
      /repo/scripts/lint.sh
      /repo/scripts/test.sh'
