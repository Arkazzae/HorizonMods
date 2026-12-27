#!/usr/bin/env python3
"""Check stained daylight at a pillar as the camera and sun move."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def load(name):
        with Image.open(folder / f"{name}.png") as image:
            return image.convert("RGB").resize((1280, 720))

    def patch(image, x, y, h=13):
        return ImageStat.Stat(image.crop((x - 20, y - h, x + 20, y + h))).mean

    def red(image, x, y):
        r, g, b = patch(image, x, y, 5)
        return r - (g + b) * 0.5

    # Track the same point on the floor while crossing the grid boundary.
    track = (616, 595, 586, 576, 566, 546, 586, 640)
    shots = [(f"step{i}", x) for i, x in enumerate(track)]
    shots.extend((name, 640) for name in ("base", "return"))
    samples = []
    for name, x in shots + [("ledge", 640), ("restore", 640)]:
        image = load(name)
        y = 480 if name == "ledge" else 416
        edge = red(image, x, y)
        nearby = red(image, x, y + 34)
        if nearby < 60 or edge < 0.85 * nearby:
            raise SystemExit(f"Pale rim in {name}, red contrast {edge:.1f} against {nearby:.1f}")
        # Only the camera pass has constant time and geometry. Later
        # edits also change exposure and allow clouds to cross the sun.
        if name not in ("ledge", "restore"):
            samples.append(edge)
    drift = max(samples) - min(samples)
    print(f"Red contrast range during the camera pass {drift:.1f}/255")
    if drift > 12 or abs(red(load("clear"), 640, 416)) > 20:
        raise SystemExit("Check grid motion and the clear skylight")

    # The moving beam should change gradually even when the centre
    # of a cell's ray first intersects the frame of the skylight.
    points = ((640, 270), (641, 515), (430, 506), (240, 230), (325, 157), (865, 440), (1100, 220))
    previous = []
    peak = 0.0
    for tick in range(6000, 7801, 50):
        image = load(f"t{tick}")
        current = [patch(image, x, y) for x, y in points]
        for a, b in zip(previous, current):
            peak = max(peak, *(abs(x - y) for x, y in zip(a, b)))
        previous = current
    print(f"Largest channel step as the sun moves {peak:.1f}/255")
    if peak > 18:
        raise SystemExit("Check the sun crossing a window frame")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
