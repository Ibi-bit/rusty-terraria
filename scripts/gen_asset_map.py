#!/usr/bin/env python3
"""Build an ID -> texture manifest from a local Terraria image dump.

The PNGs are extracted from the user's own install by extract-assets.sh and
are never committed. This manifest is also local.
"""
import argparse
import re
import struct
from pathlib import Path

KINDS = {
    "Tiles": ("tile", 16, 16, 18, 18),
    "Wall": ("wall", 32, 32, 36, 36),
    "NPC": ("npc", None, None, None, None),
    "Item": ("item", None, None, None, None),
    "Projectile": ("projectile", None, None, None, None),
}

NAME_RE = re.compile(r"^(Tiles|Wall|NPC|Item|Projectile)_(-?\d+)$")


def png_size(path: Path) -> tuple[int, int]:
    with path.open("rb") as f:
        header = f.read(24)
    if header[:8] != b"\x89PNG\r\n\x1a\n" or header[12:16] != b"IHDR":
        raise ValueError(f"{path}: not a PNG")
    return struct.unpack(">II", header[16:24])


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="assets/images")
    parser.add_argument("--out", default="assets/asset-map.tsv")
    args = parser.parse_args()

    images = Path(args.images)
    if not images.is_dir():
        raise SystemExit(f"missing {images}; run scripts/extract-assets.sh")

    rows = []
    for path in sorted(images.glob("*.png")):
        match = NAME_RE.match(path.stem)
        if not match:
            continue
        kind, frame_w, frame_h, stride_x, stride_y = KINDS[match.group(1)]
        width, height = png_size(path)
        if frame_w is None:
            frame_w, frame_h = width, height
            stride_x, stride_y = width, height
        cols = width // stride_x if stride_x else 1
        rows_n = height // stride_y if stride_y else 1
        rows.append(
            (
                kind,
                int(match.group(2)),
                path.name,
                width,
                height,
                frame_w,
                frame_h,
                cols,
                rows_n,
            )
        )

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w") as f:
        f.write("kind\tid\tfile\twidth\theight\tframe_w\tframe_h\tcols\trows\n")
        for row in rows:
            f.write("\t".join(str(value) for value in row) + "\n")

    counts = {}
    for row in rows:
        counts[row[0]] = counts.get(row[0], 0) + 1
    print(f"{out}: {len(rows)} textures")
    for kind in sorted(counts):
        print(f"  {kind}: {counts[kind]}")
    for kind, expected in (("tile", 754), ("wall", 367), ("npc", 697), ("item", 6196), ("projectile", 1137)):
        missing = expected - counts.get(kind, 0)
        if missing:
            print(f"  missing {kind}: {missing}/{expected}")


if __name__ == "__main__":
    main()
