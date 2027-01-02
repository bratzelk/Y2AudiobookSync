"""Run inside the disposable SDK test container after scripts/check-store.sh builds the simulator."""
import json
from mutagen.id3 import ID3
import struct
import zlib
import os
from pathlib import Path
import ssl
import runpy
import subprocess
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

program = Path(sys.argv[1]).resolve()
root = Path.cwd()
hits = []
broken = True
ranges = []
drop_second_block = False
pause_second_block = False
fail_parts = set()
slow = False
frame = bytes.fromhex("fffb9000") + bytes(413)
old_tag = b"ID3\x03\0\0\0\0\0\x0cTALB\0\0\0\x02\0\0\x006"
parts = [old_tag + frame * 5, frame * 6]


def verify_audio(folder):
    files = sorted(Path(folder).rglob("*.mp3"))
    for i, path in enumerate(files):
        tags = ID3(path)
        assert str(tags["TALB"]) == "Test Book"
        assert str(tags["TPE1"]) == str(tags["TPE2"]) == "Author"
        assert str(tags["TRCK"]) == str(i + 1)
        assert str(tags["TXXX:Y2 Sync tag bytes"]) == "131072"
        assert str(tags["TIT2"]) == f"Part {i + 1}"
        assert tags.getall("APIC")[0].data == cover
        assert len(parts[i]) + 131072 == path.stat().st_size
        assert path.read_bytes()[tags.size:] == parts[i].removeprefix(old_tag)
    return len(files)


book = {"id": "book-1", "media": {
    "duration": 27240.0,
    "metadata": {"title": "Test Book", "authorName": "Author", "narrators": ["Sam Lee"],
                 "series": [{"name": "The Tidal Archives", "sequence": "2"}],
                 "description": "<p>At low tide, a door appears in the harbour wall. Behind it, "
                                "Mara finds a library of maps for islands that no longer exist.</p>"
                                "<p>One map bears her father’s handwriting &amp; tomorrow’s date. "
                                "With the tide already turning, she must decide which route to trust "
                                "before the harbour closes over the door again.</p>"},
    "audioFiles": [{"index": n, "ino": str(n), "metadata": {"filename": f"{n}.mp3", "size": len(data)}}
                   for n, data in enumerate(parts, 1)]}}


def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))


# A synthetic cover with a spine and two contrasting paper bands.
def row(y):
    return b"\0" + b"".join(bytes(rgb) for x in range(64) for rgb in [
        (36, 56, 80) if x < 7 else (255, 218, 154) if y in (10, 11, 38, 39) else (26, 121, 132)])


cover = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 64, 64, 8, 2, 0, 0, 0))
         + chunk(b"IDAT", zlib.compress(b"".join(map(row, range(64))))) + chunk(b"IEND", b""))
other = {"id": "book-2", "media": {"metadata": {"title": "Another Book", "authorName": "Writer"},
         "audioFiles": [{"index": 1, "ino": "3", "metadata": {"filename": "3.mp3", "size": 4}}]}}
concurrent = False
overlap = threading.Event()
in_flight = threading.Event()


class Server(BaseHTTPRequestHandler):
    def send(self, value, status=200, truncate=False):
        audio = isinstance(value, bytes)
        data = value if audio else json.dumps(value).encode()
        self.send_response(status)
        self.send_header("Content-Type", "audio/mpeg" if audio else "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data[:2] if truncate else data)

    def do_POST(self):
        if self.path == "/api/v1/libraries/7/books":
            assert self.headers.get("Authorization") == "Bearer a"
            query = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            assert query["pagination"] == {"page": 0, "size": 50}
            assert "m4b" in query["filter"]["rules"][0]["value"]
            return self.send({"items": [{"id": 31, "title": "Test Book", "authors": ["Author"]}], "total": 1})
        if self.path == "/login" and json.loads(self.rfile.read(int(self.headers["Content-Length"]))) == {
                "username": "a", "password": "b"}:
            self.send({"user": {"accessToken": "first", "refreshToken": "second"}})
        elif self.path == "/auth/refresh" and self.headers.get("x-refresh-token") == "second":
            hits.append("refresh")
            self.send({"user": {"accessToken": "renewed", "refreshToken": "third"}})
        else:
            self.send({}, 401)

    def do_GET(self):
        if self.headers.get("Authorization") not in ("Bearer a", "Bearer renewed"):
            return self.send({}, 401)
        if self.path == "/api/v1/libraries":
            return self.send([{"id": 7, "name": "Library"}])
        if self.path == "/api/v1/books/31":
            return self.send({"id": 31, "description": "A journey at sea.",
                              "seriesName": "The Tidal Archives", "seriesIndex": "2"})
        if self.path == "/api/v1/audiobooks/31/manifest":
            return self.send({"book": {"id": 31, "title": "Test Book", "authors": ["Author"]},
                              "assets": [{"fileId": 9, "format": "m4b", "sizeBytes": None},
                                         {"fileId": 11, "format": "mp3", "sizeBytes": len(frame)}]})
        if self.path == "/api/v1/books/files/9/download":
            hits.append("m4b")
            return self.send(b"\x00\x00\x00\x18ftypM4B " + bytes(1024))
        if self.path == "/api/v1/books/files/11/download":
            hits.append("mp3")
            return self.send(frame)
        if self.path == "/api/v1/books/31/cover?medium=audio":
            return self.send(cover)
        if self.path == "/api/libraries":
            return self.send({"libraries": [{"name": "Books", "mediaType": "book", "id": "lib"}]})
        if self.path == "/api/libraries/lib/search?q=a":
            hits.append("search")
            return self.send({"book": [{"libraryItem": book}]})
        if self.path.startswith("/api/libraries/lib/items?"):
            items = [book, other]
            if concurrent:
                items += [dict(book, id=f"preview-{i}") for i in range(4)]
            return self.send({"results": items, "total": len(items)})
        if self.path.startswith("/api/items/preview-"):
            return self.send(cover)
        if self.path == "/api/items/book-1/cover?format=jpeg&width=384":
            return self.send(cover)
        if self.path == "/api/items/book-2/cover?format=jpeg&width=384":
            return self.send(b"invalid cover")
        if self.path == "/api/items/book-2?expanded=1":
            if in_flight.is_set():
                overlap.set()
            return self.send(other)
        if self.path == "/api/items/book-2/file/3/download":
            hits.append(3)
            return self.send(frame[:4])
        if self.path == "/api/items/book-1?expanded=1":
            return self.send(book)
        for n, data in enumerate(parts, 1):
            if self.path == f"/api/items/book-1/file/{n}/download":
                start, end = map(int, self.headers["Range"].removeprefix("bytes=").split("-"))
                assert end < len(data)
                ranges.append((n, start))
                if n in fail_parts:
                    return self.send({}, 503)
                if pause_second_block and start == 1048576:
                    time.sleep(1.6)
                if drop_second_block and start == 1048576:
                    return self.send(data[start:end + 1], 206, truncate=True)
                if not start:
                    hits.append(n)
                if concurrent and n == 1 and not start:
                    in_flight.set()
                    time.sleep(1.5)
                    in_flight.clear()
                if concurrent and n == 2 and not start:
                    time.sleep(1.8)
                if slow:
                    time.sleep(1.3)
                try:
                    return self.send(data[start:end + 1], 206, truncate=broken and n == 2)
                except (ssl.SSLEOFError, BrokenPipeError):
                    if not slow:
                        raise
                    return  # Back closed the delayed transfer.
        self.send({}, 404)


def type_text(value):
    keys = "abcdefghijklmnopqrstuvwxyz0123456789 .,-@/:_"
    at = 0
    script = ""
    for char in value:
        pos = keys.index(char)
        if pos != at:
            script += f"wheel {pos - at};"
        script += "select;"
        at = pos
    return script + "play;"


def run(script, card="", data="data", files="files"):
    for name in (data, files + "/internal", files + "/sd", "shots"):
        Path(name).mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, Y2_SIM_SCRIPT="wait 300;" + script + "wait 600;end",
               Y2_SIM_CARD=card, Y2_SIM_SHOTS=str(root / "shots"),
               Y2_PROGRAM_ID="audiobook-sync", Y2_PROGRAM_DATA=str(root / data),
               Y2_SIM_PERMISSIONS="network music", Y2_SIM_FILES=str(root / files))
    # The player resolves y2_asset paths relative to the installed application.
    subprocess.run([program], cwd=root / "app", env=env, timeout=25, check=True)


# Keep temporary pairing frames inside the disposable container, out of public previews.
run("select;select;wheel 2;select;wait 1200;shot pairing;dark;wait 400;light;wait 300;"
    "shot awake;back;wait 300;shot cancelled;", data="pairing-data")
pairing = Path("shots/pairing.ppm").read_bytes()
assert pairing.count(b"\xff\xff\xff") > 8000, "Pairing QR was not displayed"
pixels = pairing.split(b"\n", 3)[3]
for x in (233, 271, 309, 363, 401, 439):
    assert any(bytes.fromhex("ffc47e") in pixels[(480*y+x-15)*3:(480*y+x+15)*3]
               for y in range(105, 169)), "Missing pairing digit"
assert Path("shots/awake.ppm").read_bytes() == pairing, "Pairing changed on wake"
assert Path("shots/cancelled.ppm").read_bytes() != pairing, "Back did not close pairing"

server = ThreadingHTTPServer(("127.0.0.1", 0), Server)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain("cert.pem", "key.pem")
server.socket = context.wrap_socket(server.socket, server_side=True)
threading.Thread(target=server.serve_forever, daemon=True).start()
address = type_text(f"127.0.0.1:{server.server_port}")
sign_in = "select;select;select;" + address + type_text("a") + type_text("b") + "wait 500;"
choose = "wheel 1;select;wait 300;wheel 1;select;wait 300;wheel -1;"
browse = "select;wait 350;select;wait 350;"
add = "select;wait 350;select;"
save = browse + add
# Cancel is the default. Private HTTP requires a deliberate second choice.
run("select;select;wheel 1;select;" + type_text("192.168.1.20:13378") + type_text("a") +
    "wait 300;shot warning;select;wait 300;shot declined;", data="http")
assert Path("shots/warning.ppm").read_bytes() != Path("shots/declined.ppm").read_bytes()
assert not Path("http/account-v2").exists()
run(sign_in + choose + save)
assert hits == ["refresh", 1, 2], hits
assert verify_audio("files/sd") == 1
broken = False
for card in ("missing", "damaged", "full"):
    original = book["media"]["audioFiles"][1]["metadata"]
    original["size"] = 5000000
    run(save, card)
    assert hits == ["refresh", 1, 2], hits
    original["size"] = len(parts[1])
slow = True
run(save + "wait 250;play;wait 150;select;wait 1200;")
assert hits == ["refresh", 1, 2, 2], hits
assert verify_audio("files/sd") == 1
slow = False
run(save)
assert hits == ["refresh", 1, 2, 2, 2], hits
assert verify_audio("files/sd") == 2
# The same repair should work on older tracks and on the app's already-tagged files.
source = Path("Test Book")
source.mkdir()
(source / "cover.png").write_bytes(cover)
for i, data in enumerate(parts, 1):
    (source / f"{i:010d}.mp3").write_bytes(data)
for folder, dest in [(source, "repaired"), ("repaired", "again"),
                     (next(Path("files/sd").rglob("Test Book")), "from-app")]:
    subprocess.run([sys.executable, "/repo/scripts/repair-mp3.py", folder, dest, "--author", "Author",
                    "--title", "Test Book"], check=True)
    assert verify_audio(dest) == 2
# Simulate a previous download with no sidecar. Opening details repairs it without audio traffic.
next(Path("files/sd").rglob("cover.png")).rename("previous-cover.png")
run(browse + "wheel -1;select;" + type_text("a") + "wait 350;" + add)
assert hits == ["refresh", 1, 2, 2, 2, "search"], hits
run("select;select;wheel 1;select;" + address + type_text("a"), data="api")
assert b"127.0.0.1" in Path("api/account-v2").read_bytes()
assert next(Path("files/sd").rglob("cover.png")).read_bytes() == cover
concurrent = True
# Different part sizes make a part-count percentage fail the progress bar check.
parts = [frame.ljust(1572864, b"a"), frame.ljust(2621440, b"b")]
for entry, payload in zip(book["media"]["audioFiles"], parts):
    entry["metadata"]["size"] = len(payload)
hits.clear()
run(browse + "next;wait 350;shot jump;previous;wheel 2;wait 55;shot glide;wait 295;shot list;wheel -2;select;" +
    "wait 350;shot details;wheel 1;wait 150;shot description;wheel 2;wait 150;shot scroll;"
    "wheel -3;wait 150;shot overview;wheel 1;select;" +
    "wait 300;wheel 1;select;wait 300;select;wait 250;play;wait 1100;shot queue;wait 2500;",
    files="parallel")
assert Path("shots/details.ppm").read_bytes() == Path("shots/overview.ppm").read_bytes()
assert Path("shots/description.ppm").read_bytes() != Path("shots/scroll.ppm").read_bytes()
# Compare only the artwork band, excluding the immediately updated title and position.
def covers(frame):
    pixels = Path("shots", frame + ".ppm").read_bytes().split(b"\n", 3)[3]
    return pixels[52 * 480 * 3:208 * 480 * 3]


assert covers("glide") != covers("list"), "Wheel movement skipped the glide"
assert Path("shots/jump.ppm").read_bytes() != Path("shots/list.ppm").read_bytes()
# First part saved, second part waiting for data. 1.5 of 4 MiB fills 165 of 440 pixels.
bar = Path("shots/queue.ppm").read_bytes().split(b"\n", 3)[3]
start = ((56 + 73) * 480 + 20) * 3
assert bar[start:start + 440 * 3] == bytes.fromhex("201709") * 165 + bytes.fromhex("e19b50") * 275
assert overlap.is_set(), "Browsing blocked during audio download"
assert hits == [1, 2, 3], hits
assert verify_audio(next(Path("parallel").rglob("Test Book"))) == 2
assert len(list(Path("parallel").rglob("*.mp3"))) == 3
assert len(list(Path("parallel").rglob("cover.png"))) == 1
# Back cancels a part, even after Play returned to browsing. A fresh app process
# must reuse the completed block without adding a second ID3 header.
concurrent = False
pause_second_block = True
ranges.clear()
run(save + "wait 200;play;wait 150;play;wait 150;play;wait 150;back;wait 1700;shot stopped;",
    files="resume")
assert ranges == [(1, 0), (1, 1048576)], ranges
assert not list(Path("resume").rglob("*.mp3"))
assert Path("data/resume-part-0-0000").stat().st_size == 1048576
pause_second_block = False
ranges.clear()
run(save + "wait 1200;", files="resume")
assert ranges[0] == (1, 1048576) and (1, 0) not in ranges, ranges
assert verify_audio("resume") == 2
assert not any(path.stat().st_size for path in Path("data").glob("resume-*"))
# Two bad parts should be counted and both attempted. Retry after recovery.
fail_parts.update((1, 2))
ranges.clear()
run(save + "wait 500;play;wait 200;shot failures;", files="fail")
assert ranges == [(1, 0), (2, 0)], ranges
assert not list(Path("fail").rglob("*.mp3"))
fail_parts.clear()
# Interrupt two M4Bs, then change only the second revision before retry.
# It must fetch the changed file from zero and reuse the unchanged prefix.
for i, entry in enumerate(book["media"]["audioFiles"]):
    entry["metadata"].update(filename=f"{i}.m4b", mtimeMs=10)
    parts[i] = b"\x00\x00\x00\x18ftypM4B " + parts[i][12:]
drop_second_block = True
run(save + "wait 900;", files="m4b")
assert not list(Path("m4b").rglob("*.m4b"))
assert len([p for p in Path("data").glob("resume-part-*") if p.stat().st_size]) == 2
drop_second_block = False
book["media"]["audioFiles"][1]["metadata"]["mtimeMs"] = 11
parts[1] = parts[1][:16] + b"new!" + parts[1][20:]
ranges.clear()
run(save + "wait 1100;", files="m4b")
assert ranges == [(1, 1048576), (2, 0), (2, 1048576), (2, 2097152)], ranges
assert [p.read_bytes() for p in sorted(Path("m4b").rglob("*.m4b"))] == parts
assert not any(p.stat().st_size for p in Path("data").glob("resume-*"))
run("wheel 4;select;wheel 1;select;", data="api")
assert not any(Path("api/account-v2").read_bytes())
assert next(Path("files/sd").rglob("Test Book")).parent.name == "Author"
hits.clear()
orbit = "select;wheel 1;select;select;" + address + type_text("a") + "wait 500;"
run(orbit + browse + "select;wait 350;shot orbit-book;wheel 1;wait 150;shot orbit-text;select;",
    data="default-storage")
assert Path("shots/orbit-book.ppm").read_bytes() != Path("shots/orbit-text.ppm").read_bytes()
assert hits == ["m4b", "mp3"], hits
assert next(Path("files/internal").rglob("*.m4b")).parent.name == "Test Book"
hits.clear()
run(orbit + choose + save + "dark;wait 1100;light;", data="orbit")
assert hits == ["m4b", "mp3"], hits
assert b"bookorbit" in Path("orbit/account-v2").read_bytes()
collision = next(Path("files/sd").rglob("*.m4b")).parent
assert collision.parent.name == "Author" and collision.name.startswith("Test Book (")
assert (collision / "cover.png").read_bytes() == cover
assert str(ID3(collision / "0000000002.mp3")["TPE1"]) == "Author"
run(save, data="orbit")
assert hits == ["m4b", "mp3"], hits
png = runpy.run_path("/sdk/y2app")["png"]
Path("pictures/description.png").write_bytes(png(Path("shots/description.ppm").read_bytes()))
for name in ("details", "list", "queue", "failures", "stopped"):
    raw = Path("shots", name + ".ppm").read_bytes()
    assert raw.startswith(b"P6\n480 360\n255\n")
    assert bytes([26,121,132]) * 10 in raw, f"Missing artwork in {name}"
    Path("pictures", name + ".png").write_bytes(png(raw))
print("Store simulator tests passed")
