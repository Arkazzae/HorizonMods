#!/usr/bin/env python3
"""Check a held torch behind an opening, glass and a sealed wall."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageStat


def check(folder):
    def load(name):
        with Image.open(folder / f"{name}.png") as image:
            if image.size != (960, 540):
                raise SystemExit("Capture at 960 × 540 and FOV 70")
            return image.convert("RGB")

    def sample(name, box=(470, 180, 490, 250)):
        return ImageStat.Stat(load(name).crop(box)).mean

    def change(a, b):
        return max(abs(x - y) for x, y in zip(a, b))

    # From the far side of the partition, the opening is on the left.
    lit = (270, 180, 340, 330)
    shade = (640, 180, 700, 330)
    dark = sample("dark", lit)
    clear = sample("glass", lit)
    red = sample("red", lit)
    leak = max(change(dark, sample("closed", lit)),
               change(sample("dark", shade), sample("gap", shade)))
    print(f"Light through the partition {leak:.2f}/255")
    if leak > 6:
        raise SystemExit("A held torch lights the far side of a solid wall")
    if clear[1] < dark[1] + 45 or change(clear, sample("gap", lit)) > 8:
        raise SystemExit("The opening and clear glass should both pass the torchlight")
    if red[0] < clear[0] - 12 or red[1] > clear[1] - 40:
        raise SystemExit("Red glass lost the tint of the transmitted beam")

    # The centre of the wall crosses the shadow as the player moves.
    # Check the old single-ray cutoff and either side of two cell centres.
    steps = [change(sample(a), sample(b)) for a, b in
             (("0.49", "0.51"), ("0.99", "1.01"), ("1.37", "1.41"), ("1.49", "1.51"))]
    print(f"Largest shadow step {max(steps):.2f}/255")
    if max(steps) > 8 or sample("1.51")[1] - sample("0.49")[1] < 45:
        raise SystemExit("The shadow jumped or stopped following the torch")

    for lamp in ("torch", "soul_lantern", "redstone_torch"):
        base = load(f"{lamp}-off")
        held = load(f"{lamp}-on")
        if change(sample(f"{lamp}-off", shade), sample("dark", shade)) < 20:
            raise SystemExit(f"Missing stationary light from {lamp}")
        diff = ImageChops.difference(base, held).resize((32, 18), Image.Resampling.BOX)
        peak = max(high for _, high in diff.getextrema())
        print(f"{lamp} peak change behind the wall {peak}/255")
        if peak > 15:
            raise SystemExit(f"The hidden torch changed the light around {lamp}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
