#!/bin/sh
# For the disposable Debian containers used by GitHub Actions.
set -eu
case "${1:-}" in
  test)
    set -- nodejs npm libblkid-dev libdbus-1-dev libgbm-dev libegl-dev libgles-dev libdrm-dev \
      libavcodec-dev libavutil-dev libavformat-dev libavfilter-dev libswresample-dev libswscale-dev
    ;;
  arm)
    dpkg --add-architecture armhf
    set -- gcc-arm-linux-gnueabihf libc6-dev-armhf-cross libblkid-dev:armhf \
      libdbus-1-dev:armhf libgbm-dev:armhf libegl-dev:armhf libgles-dev:armhf libdrm-dev:armhf
    ;;
  *) echo 'Usage: debian-deps.sh test|arm' >&2; exit 2 ;;
esac
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y --no-install-recommends pkg-config python3 "$@"
