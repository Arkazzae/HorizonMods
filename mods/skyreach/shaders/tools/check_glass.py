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
        # The glass is pale and the lanterns are teal, so compare the two sides with each other.
        if (left[2] - left[0]) - (right[2] - right[0]) < 20:
            raise SystemExit(f"Missing blue or red light in {scene}")
        # Where the beams overlap, the colour lies between the two sides.
        if scene != "skylight":
            cool = [(color[2] - color[0]) / sum(color) for color in (left, middle, right)]
            if cool[1] > cool[0] - 0.02 or cool[1] < cool[2] + 0.02:
                raise SystemExit(f"Missing overlap of the two beams in {scene}")

        # A hard seam can hide inside the average of the middle patch.
        row = [rgb(x, 6) for x in range(600, 1176, 6)]
        jump = max(abs(a - b) for p, q in zip(row, row[1:]) for a, b in zip(p, q))
        if jump > 15:
            raise SystemExit(f"Hard edge in {scene}, channel jump {jump:.1f}/255")

    def passed(scene, x):
        box = (x - 48, 750, x + 48, 830)
        clear, glass = (sum(ImageStat.Stat(sample(name, box)).mean) for name in ("plain", scene))
        return glass / clear

    for scene in ("split", "panes"):
        strip(scene, 790)
        # Both beams reach the middle, so against clear glass it is no darker than the sides.
        left, middle, right = (passed(scene, x) for x in (370, 864, 1360))
        print(f"{scene}, light kept from left to right {left:.2f} {middle:.2f} {right:.2f}")
        if middle < (left + right) / 2:
            raise SystemExit(f"Dark gap between the two beams in {scene}")
        # Bright scenery seen through the panes must keep the same dye as the cast.
        for x, dyed in ((480, 2), (973, 0)):
            box = (x, 230, x + 310, 480)
            clear, glass = (ImageStat.Stat(sample(name, box)).mean for name in ("plain", scene))
            shift = (glass[dyed] - glass[1]) - (clear[dyed] - clear[1])
            print(f"{scene} at {x}, dye against clear glass {shift:.1f}")
            if shift < 40:
                raise SystemExit(f"Washed out glass in {scene}")
    strip("ceiling", 220)
    strip("skylight", 700)

    floor = (320, 740, 1408, 850)
    red, green, blue = ImageStat.Stat(sample("green", floor)).mean
    if green < max(red, blue) + 40:
        raise SystemExit("Lime glass did not turn the floor green")
    # Exposure adapts after the clock jumps to noon. Check the colour on
    # each side separately so opposite residual tints cannot cancel out.
    # The noon sun is warm, so its patch on white concrete is not quite neutral.
    for x in (320, 1040):
        casts = []
        for scene in ("sky", "skyagain"):
            rgb = ImageStat.Stat(sample(scene, (x, 640, x + 368, 800))).mean
            casts.append((rgb[0] - rgb[1], rgb[1] - rgb[2]))
            if min(rgb) < 120 or max(rgb) - min(rgb) > 12:
                raise SystemExit(f"Clear roof left a cast in {scene} at {x}, got {rgb}")
        if max(abs(a - b) for a, b in zip(*casts)) > 2:
            raise SystemExit(f"The clear roof kept some of the dye at {x}")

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
