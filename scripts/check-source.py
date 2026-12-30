"""Fail closed on unreviewed dependencies, unsafe calls and duplicate C blocks."""
import hashlib
import json
from pathlib import Path
import re
import sys

store = Path("store")
manifest = json.loads((store / "manifest.json").read_text())
if (manifest["id"] != "audiobookshelf-sync" or manifest["api"] != 3 or
        manifest["permissions"] != ["network", "music"] or manifest["role"] != "app"):
    sys.exit("Unexpected store identity, API or permissions")

files = [p for p in (store / "vendor").rglob("*") if p.is_file()] + list(store.glob("LICENSE-*"))
actual = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
if actual != json.loads(Path("scripts/dependencies.json").read_text()):
    sys.exit("Dependency set differs from the reviewed source hashes")

forbidden = re.compile(r"\b(gets|strcpy|strcat|sprintf|vsprintf|system|popen|alloca|rand|y2_music_remove)\s*\(")
blocks = {}
for path in sorted(store.rglob("*")):
    if path.suffix not in {".c", ".h", ".cpp", ".cc", ".hpp"} or str(path) in actual:
        continue
    if path.parent != store or path.suffix not in {".c", ".h"}:
        sys.exit(f"Unlinted source location: {path}")
    source = path.read_text()
    match = forbidden.search(source) or re.search(r"\b(TODO|FIXME|NOLINT)\b|#\s*pragma.*ignored", source)
    if match:
        sys.exit(f"{path}: disallowed construct {match.group()}")
    lines = [(n, line.strip()) for n, line in enumerate(source.splitlines(), 1)
             if line.strip() and not line.strip().startswith("//")]
    for start in range(len(lines) - 19):
        block = tuple(line for _, line in lines[start:start+20])
        if len(re.findall(r"\w+|[^\s\w]", " ".join(block))) < 100:
            continue
        here = f"{path}:{lines[start][0]}"
        if block in blocks:
            sys.exit(f"Repeated 20-line C block at {here} and {blocks[block]}")
        blocks[block] = here
