"""Fail closed on unreviewed dependencies, unsafe calls and duplicate C blocks."""
import hashlib
import json
from pathlib import Path
import re
import sys

# Preserve quoted literals and compound operators when comparing C token runs.
token_pattern = re.compile(
    r"""//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|"""
    r"""(?:\d|\.\d)(?:[eEpP][+-]|[\w.])*|"""
    r"""\w+|>>=|<<=|\.\.\.|->|\+\+|--|&&|\|\||<<|>>|##|[+*/%&|^!=<>-]=|\S""", re.S)


keywords = set("""
    auto break case char const continue default do double else enum extern float for goto
    if inline int long register restrict return short signed sizeof static struct switch
    typedef union unsigned void volatile while _Alignas _Alignof _Atomic _Bool _Complex
    _Generic _Imaginary _Noreturn _Static_assert _Thread_local bool
""".split())


def classify(tokens, i):
    token = tokens[i]
    if token[0] in ('"', "'"):
        return token[0]
    if token[0].isdigit() or (token.startswith(".") and token[1:2].isdigit()):
        return "<number>"
    if token in ("true", "false"):
        return "<bool>"
    if (not token.isidentifier() or token in keywords or token == "NULL"
            or (i and tokens[i - 1] in (".", "->"))
            or (i + 1 < len(tokens) and tokens[i + 1] == "(")):
        return token
    return None


def normalized(tokens, kinds, start):
    # Number identifiers by first use within this window. x+x must not match a+b.
    names = {}
    return tuple(kinds[i] or names.setdefault(tokens[i], len(names))
                 for i in range(start, start + 100))


def check_structure(path, source, seen):
    if len(source.splitlines()) > 400:
        sys.exit(f"{path}: exceeds 400 lines")
    tokens = []
    lines = []
    line = 1
    previous = 0
    for match in token_pattern.finditer(source):
        line += source.count("\n", previous, match.start())
        previous = match.start()
        if not match[0].startswith(("//", "/*")):
            tokens.append(match[0])
            lines.append(line)
    kinds = [classify(tokens, i) for i in range(len(tokens))]
    for start in range(len(tokens) - 99):
        # Keep exact matching independent of the tokens outside the window.
        for mode, block in (("exact", tuple(tokens[start:start + 100])),
                            ("normalized", normalized(tokens, kinds, start))):
            first = seen.setdefault((mode, block), (path, start, lines[start]))
            if first[0] != path or start - first[1] >= 100:
                sys.exit(f"Repeated 100-token C block ({mode}) at {path}:{lines[start]} "
                         f"and {first[0]}:{first[2]}")


store = Path("store")
manifest = json.loads((store / "manifest.json").read_text())
if (manifest["id"] != "audiobook-sync" or manifest["api"] != 3 or
        manifest["permissions"] != ["network", "music"] or manifest["role"] != "app"):
    sys.exit("Unexpected store identity, API or permissions")

files = [p for p in (store / "vendor").rglob("*") if p.is_file()] + list(store.glob("LICENSE-*"))
actual = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
if actual != json.loads(Path("scripts/dependencies.json").read_text()):
    sys.exit("Dependency set differs from the reviewed source hashes")

forbidden = re.compile(r"\b(gets|strcpy|strcat|sprintf|vsprintf|system|popen|alloca|rand|y2_music_remove)\s*\(")
blocks = {}
token_blocks = {}
for path in sorted(store.rglob("*")):
    if path.suffix not in {".c", ".h", ".cpp", ".cc", ".hpp"} or str(path) in actual:
        continue
    if path.parent != store or path.suffix not in {".c", ".h"}:
        sys.exit(f"Unlinted source location: {path}")
    source = path.read_text()
    check_structure(path, source, token_blocks)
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
