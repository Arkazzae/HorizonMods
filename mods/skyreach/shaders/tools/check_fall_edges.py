#!/usr/bin/env python3
"""Check the two waterfall close-ups described in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median

from PIL import Image, ImageStat


def luminance(path):
    with Image.open(path) as image:
        if image.size != (1728, 972):
            raise SystemExit(f"{path} must be 1728 by 972 pixels")
        return image.convert("L")


def crest_loss(water):
    # Average across the current so animated strands do not count as a ledge.
    bands = [ImageStat.Stat(water.crop((400, y, 1328, y + 15))).mean[0]
             for y in range(255, 585, 15)]
    above, rock, below = (median(bands[a:b]) for a, b in ((0, 3), (4, 10), (12, 21)))
    if not 95 < below < 245:
        raise SystemExit("Check the crest camera and lighting")
    return min(above, below) - rock


def pool_loss(water):
    # The waterline rises by 0.147 pixels per horizontal pixel at this pose.
    # Measure parallel strips above and below it, ignoring isolated foam glints.
    bands = []
    for y in range(657, 806, 9):
        strip = []
        for x in range(60, 910, 12):
            top = y - round(0.147 * x)
            strip.append(ImageStat.Stat(water.crop((x, top, x + 12, top + 9))).mean[0])
        bands.append(median(strip))
    nearby = min(median(bands[:4]), median(bands[-4:]))
    if not 130 < nearby < 245:
        raise SystemExit("Check the pool camera and lighting")
    return nearby - min(bands[5:12])


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("crest", type=Path)
    parser.add_argument("pool", type=Path)
    args = parser.parse_args()
    crest = crest_loss(luminance(args.crest))
    pool = pool_loss(luminance(args.pool))
    print(f"Brightness loss out of 255, crest {crest:.2f}, pool {pool:.2f}")
    if crest > 12:
        raise SystemExit("The ledge is visible through the falling water")
    if pool > 12:
        raise SystemExit("A dark seam separates the waterfall from the pool")


if __name__ == "__main__":
    main()
