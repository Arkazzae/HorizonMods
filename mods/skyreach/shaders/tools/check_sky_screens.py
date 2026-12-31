#!/usr/bin/env python3
"""Check coloured daylight under a skylight covered by partial blocks."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def samples(name):
        # The back wall is out of the direct beam. The floor is in it at noon.
        with Image.open(folder / f"{name}.png") as image:
            shot = image.convert("RGB").resize((1280, 720))
        return [ImageStat.Stat(shot.crop((600, y - 15, 680, y + 15))).mean
                for y in (350, 425, 605)]

    def delta(a, b):
        return max(abs(x - y) for p, q in zip(a, b) for x, y in zip(p, q))

    clear, stone = samples("clear"), samples("stone")
    span = clear[1][0] - stone[1][0]
    if span < 80:
        raise SystemExit("Check the open skylight and solid roof references")
    for name in ("solid", "undertop", "slab"):
        for r, g, b in samples(name):
            if r > stone[1][0] + 0.18 * span or r > max(g, b) + 5:
                raise SystemExit(f"Daylight crosses the sealed {name} screen")

    # Red over green. The dye is pale and the shade is blue, so the wall
    # turns warmer than under clear glass without looking red.
    def hue(rgb):
        return rgb[0] / rgb[1]

    # A lid at the top leaves a gap for light arriving from the sides.
    upper, _, floor = samples("upper")
    bare = hue(samples("upper_clear")[0])
    print(f"Wall hue under a raised lid {hue(upper):.2f}, with clear glass {bare:.2f}")
    if upper[0] < stone[0][0] + 12 or hue(upper) < bare + 0.03 or floor[0] > clear[2][0] - 40:
        raise SystemExit("Check indirect light beneath the raised lid")

    for name in ("cutout", "upright", "fence", "bars", "closed", "opened"):
        wall, lower, floor = samples(name)
        gain = (lower[0] - stone[1][0]) / span
        print(f"{name} wall gain {gain:.1%}, wall hue {hue(wall):.2f}, floor RGB", *map(round, floor))
        # A wall in full daylight has a hue of 0.90 under clear glass.
        bare = hue(samples("cutout_clear")[0]) if name == "cutout" else 0.90
        if hue(wall) < bare + 0.05 or floor[0] < 1.08 * max(floor[1:]):
            raise SystemExit(f"Lost the red filter under {name}")
        if name == "cutout":
            if not 0.2 < gain < 0.8:
                raise SystemExit("Check the holes in the oak trapdoors")
        elif not 0.65 < gain < 0.985:
            raise SystemExit(f"Check projected coverage of {name}")

    closed = samples("closed")
    for name in ("still0", "still1", "still2", "shut"):
        if delta(closed[:2], samples(name)[:2]) > 5:
            raise SystemExit(f"Unstable gate shadow in {name}")
    if delta(clear[:2], samples("again")[:2]) > 5:
        raise SystemExit("Roof shadow remained after removing the gates")

    # The moving pool on the floor can leave the frame. Track the wall only.
    frames = [samples(f"t{tick}")[:2] for tick in range(6000, 7801, 100)]
    peak = max(delta(a, b) for a, b in zip(frames, frames[1:]))
    print(f"Largest wall channel step as the sun moves {peak:.1f}/255")
    if peak > 15:
        raise SystemExit("The projected shadow jumps as the sun moves")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
