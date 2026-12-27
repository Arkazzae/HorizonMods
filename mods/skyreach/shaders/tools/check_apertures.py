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
        cast = min(b - g for _, g, b in edge)
        print(f"{name} minimum blue minus green {cast:.1f}")
        if cast < 45:
            raise SystemExit(f"White band at the edge of {name}")

    stripes = load("floor")
    # Sample the centres of adjacent one-block stripes. Their edges
    # should blend without turning the entire row the same purple.
    contrast = []
    for x, sign in ((478, -1), (559, 1), (640, -1), (721, 1), (802, -1)):
        r, _, b = rgb(stripes, x, 330, 7)
        contrast.append(sign * (r - b))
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
        if colour[channel] < max(c for i, c in enumerate(colour) if i != channel) + 30:
            raise SystemExit(f"Wrong colour on the pillar at {x}")

    large = load("large")
    hole = load("hole")
    if rgb(hole, 640, 605)[0] < 130 or rgb(hole, 640, 350)[0] > rgb(large, 640, 350)[0] - 25:
        raise SystemExit("Check the pool of sunlight and wall brightness under the small aperture")

    red = rgb(large, 640, 605)
    stack = rgb(load("stack"), 640, 605)
    if stack[0] > red[0] * 0.75 or red[0] - red[1] < 60:
        raise SystemExit("The second sheet of glass did not filter the first")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
