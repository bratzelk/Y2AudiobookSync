#!/bin/sh
# Run with Y2Linux's cross compiler, sysroot pkg-config.
set -eu
cd "$(dirname "$0")/.."
target=armv7-unknown-linux-gnueabihf
cargo build --locked --release --target "$target" -p audiobookshelf
python3 - "${CARGO_TARGET_DIR:-target}/$target/release/audiobookshelf" <<'PY'
import json
import pathlib
import subprocess
import sys
import zipfile

binary = pathlib.Path(sys.argv[1])
manifest = pathlib.Path("manifest.json")
info = json.loads(manifest.read_text())
if info["exec"] != binary.name or info["id"] != "audiobookshelf":
    raise SystemExit("Unexpected executable or program id")
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--no-deps", "--format-version", "1",
]))
crate = next(p for p in metadata["packages"] if p["name"] == info["id"])
if info["version"] != crate["version"]:
    raise SystemExit("The versions in Cargo.toml and manifest.json must match")
if info["schema"] != 1 or info["api"] != 2 or info["role"] != "app":
    raise SystemExit("Expected a Y2Linux interface 2 app")
if info.get("permissions") != ["full_access"]:
    raise SystemExit("Writing books to shared storage requires full access")
with binary.open("rb") as executable:
    header = executable.read(52)
if header[:6] != b"\x7fELF\x01\x01" or header[18:20] != b"\x28\x00":
    raise SystemExit("Expected 32-bit little-endian ARM ELF")
out = pathlib.Path("out")
out.mkdir(exist_ok=True)
archive = out / f"Audiobookshelf-{info['version']}-Y2.zip"
with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as package:
    for source in (
        binary, manifest, pathlib.Path("LICENSE"), pathlib.Path("LICENSE-Reborn"), pathlib.Path("LICENSE-OpenSSL"),
        pathlib.Path("assets/fonts/OpenSans-OFL.txt"),
    ):
        package.write(source, "Apps/audiobookshelf/" + source.name)
with zipfile.ZipFile(archive) as package:
    if package.testzip() is not None:
        raise SystemExit("Corrupt installer archive")
print(archive)
PY
