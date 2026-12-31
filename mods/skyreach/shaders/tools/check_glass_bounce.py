#!/usr/bin/env python3
"""Measure reflected daylight on the back wall under a red skylight."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def wall(name):
        with Image.open(folder / f"{name}.png") as image:
            shot = image.convert("RGB").resize((1280, 720))
        return [ImageStat.Stat(shot.crop((600, y - 6, 680, y + 6))).mean
                for y in (250, 350, 425, 468)]

    def red(rgb):
        r, g, b = rgb
        return r - (g + b) * 0.5

    white, black, restored = map(wall, ("white", "black", "white_return"))
    # Compare colour, since exposure can shift when a dark floor fills the view.
    gain = [red(a) - red(b) for a, b in zip(white, black)]
    print("Red contrast gained with a white floor, top to bottom", *map(round, gain))
    if gain[1] < 3 or gain[2] < 6 or gain[2] < gain[0] + 5:
        raise SystemExit("The reflected colour should be strongest near the floor")
    # The joins are as dark as under clear glass, where the ratio is 0.62.
    if white[0][0] < 0.55 * white[1][0] or white[3][0] < 0.55 * white[2][0]:
        raise SystemExit("Dark band where the wall meets the ceiling or floor")
    if max(abs(x - y) for a, b in zip(white, restored) for x, y in zip(a, b)) > 6:
        raise SystemExit("The light did not recover after restoring the floor")
    if any(max(rgb) > 80 or red(rgb) > 5 for rgb in wall("sealed")):
        raise SystemExit("Daylight remained after sealing the skylight")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
