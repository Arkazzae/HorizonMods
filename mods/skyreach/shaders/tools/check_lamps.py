#!/usr/bin/env python3
"""Measure a fixed camera's view of the white concrete room in the Skyreach test guide."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageStat


def patch(path, bounds, mode="L"):
    with Image.open(path) as image:
        scale = (image.width / 1728, image.height / 972) * 2
        return image.crop(tuple(round(x * k) for x, k in zip(bounds, scale))).convert(mode)


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder

    floor = (698, 706, 1018, 848)
    panel = patch(folder / "panel.png", floor)
    other = patch(folder / "repeat.png", floor)
    if panel.size != other.size:
        raise SystemExit("Use the same resolution for both shots")
    diff = ImageChops.difference(panel, other)
    noise = ImageStat.Stat(diff).mean[0]
    print(f"Panel mean absolute change: {noise:.2f}/255")
    if noise > 4 or ImageStat.Stat(panel).mean[0] < 60:
        raise SystemExit("The light through the window flickers or is missing")

    wall = (650, 390, 750, 450)
    levels = [ImageStat.Stat(patch(folder / f"{name}.png", wall)).mean[0]
              for name in ("off", "tinted", "clear")]
    print("Torch alone, lamps behind tinted glass, lamps behind clear glass:", *map(round, levels))
    off, tinted, clear = levels
    if abs(tinted - off) > 15 or clear - tinted < 35:
        raise SystemExit("Check light transmission through tinted and ordinary glass")

    # The wall can stay dark while a hidden lamp still tints the floor.
    samples = [ImageStat.Stat(patch(folder / name, floor, "RGB")).mean
               for name in ("off.png", "tinted.png")]
    shift = max(abs(a - b) for a, b in zip(*samples))
    print(f"Largest change in mean floor colour: {shift:.2f}/255")
    if shift > 8:
        raise SystemExit("Hidden lights changed the colour of the floor")


if __name__ == "__main__":
    main()
