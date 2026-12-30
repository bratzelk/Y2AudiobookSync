#!/bin/sh
# Compatibility entry point for the earlier SDK development container.
set -eu
cd "$(dirname "$0")"
./lint.sh
exec ./test.sh
