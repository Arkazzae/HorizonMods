#!/usr/bin/env python3
"""Check coloured light in the split glass room in the Skyreach test guide."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageChops, ImageStat

from check_lamps import patch


def check(folder):
    def sample(scene, box):
        return patch(folder / f"{scene}.png", box, "RGB")

    def strip(scene, y):
        band = sample(scene, (0, y - 40, 1728, y + 40)).resize((1728, 80))

        def rgb(x, width):
            return ImageStat.Stat(band.crop((x, 0, x + width, 80))).mean

        left, middle, right = (rgb(x - 48, 96) for x in (370, 864, 1360))
        print(scene, *(tuple(map(round, color)) for color in (left, middle, right)))
        if left[2] - left[0] < 45 or right[0] - right[1] < 25:
            raise SystemExit(f"Missing blue or red light in {scene}")
        if scene != "skylight" and min(middle[0], middle[2]) - middle[1] < 12:
            raise SystemExit(f"Missing violet overlap in {scene}")

        # A hard seam can hide inside the average of the middle patch.
        row = [rgb(x, 6) for x in range(600, 1176, 6)]
        jump = max(abs(a - b) for p, q in zip(row, row[1:]) for a, b in zip(p, q))
        if jump > 15:
            raise SystemExit(f"Hard edge in {scene}, channel jump {jump:.1f}/255")

    for scene in ("split", "panes"):
        strip(scene, 790)
        # Bright scenery seen through the panes must keep the same dye as the cast.
        left = ImageStat.Stat(sample(scene, (480, 230, 790, 480))).mean
        right = ImageStat.Stat(sample(scene, (973, 230, 1283, 480))).mean
        if left[2] - left[1] < 45 or right[0] - right[1] < 45:
            raise SystemExit(f"Washed out glass in {scene}")
    strip("ceiling", 220)
    strip("skylight", 700)

    floor = (320, 740, 1408, 850)
    red, green, blue = ImageStat.Stat(sample("green", floor)).mean
    if green < max(red, blue) + 40:
        raise SystemExit("Lime glass did not turn the floor green")
    # Exposure adapts after the clock jumps to noon. Check the colour on
    # each side separately so opposite residual tints cannot cancel out.
    for scene in ("sky", "skyagain"):
        for x in (320, 1040):
            rgb = ImageStat.Stat(sample(scene, (x, 640, x + 368, 800))).mean
            if min(rgb) < 120 or max(rgb) - min(rgb) > 8:
                raise SystemExit(f"Clear roof left a cast in {scene} at {x}, got {rgb}")

    for before, after in (("plain", "again"), ("split", "repeat")):
        diff = ImageChops.difference(sample(before, floor), sample(after, floor))
        change = max(ImageStat.Stat(diff).mean)
        print(f"{before} to {after}, largest mean channel change {change:.2f}/255")
        if change > 5:
            raise SystemExit(f"Unstable light or stale tint in {after}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
