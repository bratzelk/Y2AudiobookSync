#!/bin/sh
# For the disposable Linux test container. Verify pinned release archives.
set -eu
case "$(uname -m)" in
  aarch64)
    deny=7058ed596d0c395c793f8b9da2a5f9c1701bcf80988bead0e3774b30fc15b68d
    machete=32271da65eee1b52af60aad7ed34c0466d05b58988fbaeadda510bcef5765282 ;;
  x86_64)
    deny=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c
    machete=785d381985140ffa172246d82089adeb7f2eb9c774d961c48f77a4494023afb5 ;;
  *) exit 1 ;;
esac
cd "$(mktemp -d)"
install_tool() {
  archive="$2-$3-$(uname -m)-unknown-linux-musl"
  curl -fsSL --retry 3 "https://github.com/$1/$2/releases/download/$3/$archive.tar.gz" -o tool.tar.gz
  echo "$4  tool.tar.gz" | sha256sum -c -
  tar -xzf tool.tar.gz "$archive/$2"
  install "$archive/$2" /usr/local/bin/
}
install_tool EmbarkStudios cargo-deny 0.22.3 "$deny"
install_tool bnjbvr cargo-machete v0.10.1 "$machete"
