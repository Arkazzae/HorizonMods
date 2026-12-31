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
        if nearby < 25 or edge < 0.85 * nearby:
            raise SystemExit(f"Pale rim in {name}, red contrast {edge:.1f} against {nearby:.1f}")
        # Only the camera pass has constant time and geometry. Later
        # edits also change exposure and allow clouds to cross the sun.
        if name not in ("ledge", "restore"):
            samples.append(edge)
    drift = max(samples) - min(samples)
    print(f"Red contrast range during the camera pass {drift:.1f}/255")
    if drift > 6 or abs(red(load("clear"), 640, 416)) > 20:
        raise SystemExit("Check grid motion and the clear skylight")

    # The moving beam should change gradually even when the centre
    # of a cell's ray first intersects the frame of the skylight.
    # The shadow of the frame has a sharper edge than the diffuse cast,
    # so the floor may change faster than the walls.
    walls = ((640, 270), (240, 230), (325, 157), (1100, 220))
    floor = ((641, 515), (430, 506), (865, 440))
    frames = [load(f"t{tick}") for tick in range(6000, 7801, 50)]
    for name, points, limit in (("walls", walls, 8), ("floor", floor, 26)):
        peak = 0.0
        for x, y in points:
            track = [patch(image, x, y) for image in frames]
            peak = max(peak, *(abs(p - q) for a, b in zip(track, track[1:]) for p, q in zip(a, b)))
        print(f"Largest channel step on the {name} as the sun moves {peak:.1f}/255")
        if peak > limit:
            raise SystemExit("Check the sun crossing a window frame")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
