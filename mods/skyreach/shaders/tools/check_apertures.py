#!/usr/bin/env python3
"""Check stained skylights at an angle and beside other glass."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def load(name):
        with Image.open(folder / f"{name}.png") as image:
            return image.convert("RGB").resize((1280, 720))

    def rgb(image, x, y, radius=10):
        return ImageStat.Stat(image.crop((x - radius, y - radius, x + radius, y + radius))).mean

    # Follow the blue side of the projected skylight as the sun moves.
    for name in ("slant", "low"):
        image = load(name)
        edge = [rgb(image, x, 606) for x in range(680, 901, 12)]
        # Bare sunlight has less blue than green.
        cast = min(b - g for _, g, b in edge)
        print(f"{name} minimum blue minus green {cast:.1f}")
        if cast < 10:
            raise SystemExit(f"White band at the edge of {name}")

    stripes = load("floor")
    # Sample the centres of adjacent one-block stripes. Their edges
    # should blend without turning the entire row the same purple.
    dye = []
    for x in (478, 559, 640, 721, 802):
        r, _, b = rgb(stripes, x, 330, 7)
        dye.append(r - b)
    contrast = [abs(a - b) for a, b in zip(dye, dye[1:])]
    print("Stripe contrast", *map(round, contrast))
    if min(contrast) < 30:
        raise SystemExit("The alternating colours merged on the floor")

    decor, clear = load("decor"), load("again")
    for x in (170, 640, 1100):
        before, after = (rgb(image, x, 340, 24) for image in (decor, clear))
        if max(abs(a - b) for a, b in zip(before, after)) > 6:
            raise SystemExit("The indoor glass post lights a wall")

    columns = load("columns")
    for x, channel in ((382, 2), (640, 0), (898, 1)):
        colour = rgb(columns, x, 330, 16)
        if colour[channel] < max(c for i, c in enumerate(colour) if i != channel) + 9:
            raise SystemExit(f"Wrong colour on the pillar at {x}")

    large = load("large")
    hole = load("hole")
    if rgb(hole, 640, 605)[0] < 130 or rgb(hole, 640, 350)[0] > rgb(large, 640, 350)[0] - 25:
        raise SystemExit("Check the pool of sunlight and wall brightness under the small aperture")

    # Two sheets darken the light more than either of them, in any order.
    red, stack, swap = (rgb(load(name), 640, 605) for name in ("large", "stack", "swap"))
    print("Red sheet", *map(round, red), "with blue above", *map(round, stack), "and below", *map(round, swap))
    if red[0] - red[1] < 20 or max(s / r for s in (stack, swap) for s, r in zip(s[:2], red)) > 0.92:
        raise SystemExit("The second sheet of glass did not filter the first")
    if max(abs(a - b) for a, b in zip(stack, swap)) > 15:
        raise SystemExit("The order of two sheets of glass changes their colour")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
