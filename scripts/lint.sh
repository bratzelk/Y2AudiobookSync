#!/bin/sh
# Linux CI and local Docker use the same tools and thresholds.
set -eu
cd "$(dirname "$0")/.."
root=$PWD
sdk=${Y2_SDK:-/sdk}
shellcheck scripts/*.sh
clang-format-14 --dry-run --Werror store/*.[ch] tests/*.c
python3 scripts/check-source.py

# Keep app headers in the normal search path. Upstream headers and the SDK
# are external dependencies, verified separately and built by y2app.
work=$(mktemp -d)
cp store/*.[ch] "$work/"
cd "$work"
clang-tidy-14 --config-file="$root/.clang-tidy" ./*.c -- -std=gnu11 -isystem "$sdk/c" -isystem "$root/store"
set -- -std=gnu11 -Wall -Wextra -Werror -Wpedantic -Wformat=2 -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wvla -Wcast-qual -Wundef -Wwrite-strings -Wswitch-enum -Wdouble-promotion -Wnull-dereference -Wimplicit-fallthrough -Wpointer-arith -Wcast-align -Wstrict-aliasing=2 -Wdate-time -fno-common -D_FORTIFY_SOURCE=2 -O2 -isystem "$sdk/c" -isystem "$root/store" \
    -Wframe-larger-than=32768 -Wstack-usage=65536 -Wformat-overflow=2 -Wformat-truncation=2
gcc "$@" -fanalyzer -c ./*.c
arm-linux-gnueabihf-gcc "$@" -mcpu=cortex-a7 -mfpu=neon-vfpv4 -mfloat-abi=hard -c ./*.c
for file in ./*.c; do
    clang-14 --analyze -std=gnu11 -isystem "$sdk/c" -isystem "$root/store" \
        -Xanalyzer -analyzer-output=text "$file" 2> findings || { cat findings; exit 1; }
    if [ -s findings ]; then cat findings; exit 1; fi
done
cppcheck -D__linux__=1 -DCHAR_BIT=8 --std=c11 --quiet --library=posix --enable=warning,performance,portability \
    --error-exitcode=1 -I"$sdk/c" -I"$root/store" ./*.c
