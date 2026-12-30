"""Repair one Y2 Audiobookshelf Sync book offline. Never writes to the source folder."""
import argparse
import hashlib
import io
from pathlib import Path
import re
import shutil
import tempfile

from mutagen.id3 import APIC, ID3, ID3NoHeaderError, TALB, TIT2, TPE1, TPE2, TRCK, TXXX
from mutagen.mp3 import MP3

MARK = "Y2 Sync tag bytes"


def digest(path, offset):
    with path.open("rb") as stream:
        stream.seek(offset)
        return hashlib.file_digest(stream, "sha256").digest()


def repair(source, target, title, author, image, mime, single):
    # Read the ID3v2 header only. Copy everything after it verbatim, including any ID3v1 tail.
    MP3(source)
    try:
        tags = ID3(source, load_v1=False)
        offset = tags.size
    except ID3NoHeaderError:
        with source.open("rb") as stream:
            if stream.read(3) == b"ID3":
                raise ValueError(f"Invalid ID3 header in {source}")
        tags, offset = ID3(), 0
    track = str(int(source.stem))
    for frame, text in ((TALB, title), (TPE1, author), (TPE2, author), (TRCK, track)):
        tags.add(frame(encoding=3, text=[text]))
    if not str(tags.get("TIT2", "")).strip():
        tags.add(TIT2(encoding=3, text=[title if single else f"Part {track}"]))
    tags.delall("APIC")
    tags.add(APIC(encoding=3, mime=mime, type=3, data=image))
    # Match store/mp3.c so reopening a repaired download doesn't enqueue it again.
    previous = int(str(tags.get("TXXX:" + MARK, "0")))
    if previous not in (0, 131072, 524288, 4325376) or previous > offset:
        raise ValueError(f"Invalid size marker in {source}")
    extra = 131072 if len(image) <= 120 * 1024 else 524288 if len(image) <= 504 * 1024 else 4325376
    tags.add(TXXX(encoding=3, desc=MARK, text=[str(extra)]))
    length = offset - previous + extra
    header = io.BytesIO()
    tags.save(header, v1=0, v2_version=4, padding=lambda info: max(0, length + info.padding))
    if len(header.getvalue()) != length:
        raise ValueError(f"Metadata does not fit in {source}")
    with source.open("rb") as src, target.open("xb") as dst:
        dst.write(header.getvalue())
        src.seek(offset)
        shutil.copyfileobj(src, dst)
    result = MP3(target).tags
    if (result.size != length or str(result["TALB"]) != title or str(result["TPE1"]) != author
            or result.getall("APIC")[0].data != image or digest(source, offset) != digest(target, length)):
        raise ValueError(f"Verification failed for {source}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, help="Book folder containing numbered MP3s and cover.jpg or cover.png")
    parser.add_argument("output", type=Path, help="New folder on your computer")
    parser.add_argument("--title", help="Defaults to the book folder name")
    parser.add_argument("--author", required=True)
    args = parser.parse_args()
    folder = args.folder.resolve(strict=True)
    output = args.output.resolve()
    title = args.title or folder.name
    if output.exists() or output.is_relative_to(folder):
        parser.error("Choose a new output directory outside the book folder")
    files = sorted(f for f in folder.iterdir() if re.fullmatch(r"[0-9]{10}\.mp3", f.name))
    cover = next((folder / n for n in ("cover.jpg", "cover.png") if (folder / n).is_file()), None)
    if not cover or not files or any(f.is_symlink() or not f.is_file() for f in [cover, *files]):
        parser.error("Expected a local cover and numbered Y2 MP3 files")
    if cover.stat().st_size > 4194304:
        parser.error("Cover exceeds 4 MiB")
    image = cover.read_bytes()
    if image.startswith(b"\xff\xd8\xff"):
        mime = "image/jpeg"
    elif image.startswith(b"\x89PNG\r\n\x1a\n"):
        mime = "image/png"
    else:
        parser.error("Expected JPEG or PNG cover data")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        ready = Path(temp) / "verified"
        ready.mkdir()
        for f in files:
            repair(f, ready / f.name, title, args.author, image, mime, len(files) == 1)
        (ready / cover.name).write_bytes(image)
        ready.rename(output)
    print(f"Verified {len(files)} tracks in {output}. Original files unchanged.")


if __name__ == "__main__":
    main()
