#!/usr/bin/env python3
"""Draws the icon of the mod, pixel by pixel.

    python3 mods/hydroflow/design/icon.py
"""
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parent.parent / "mod/icon.png"
INK = {
    "K": "#12142a", "W": "#f4fbff", "L": "#bfe4fb", "P": "#8fc3ea",
    "M": "#a6f5e6", "A": "#55e6d6", "B": "#22b3bd", "D": "#1f7a9c", "N": "#1f4a78",
}
# A breaker just before it topples.
WAVE = """
......KKKKKK....
....KKWWWWWWKK..
...KWWWLWWLWWWK.
..KWWLMMAALLWWWK
..KWLMAABBKKLWLK
.KWLMAABBK..KWPK
.KWLAABBK...KPWK
.KLMAABDK....KK.
KWLMABBDK..K....
KWMAABBDK.KWK...
KLMAABBBDKKPKKK.
KLAABBBBDDKKWWLK
KMAABDBBBDDLLMAK
KAABBDDBBBBAABBK
KBDDDNNDDDDDDNNK
.KKKKKKKKKKKKKK.
"""

rows = WAVE.split()
assert len(rows) == 16 and all(len(row) == 16 for row in rows), [len(row) for row in rows]
image = Image.new("RGBA", (16, 16))
for y, row in enumerate(rows):
    for x, ink in enumerate(row):
        if ink != ".":
            image.putpixel((x, y), (*bytes.fromhex(INK[ink][1:]), 255))
image.resize((128, 128), Image.Resampling.NEAREST).save(OUT, optimize=True)
