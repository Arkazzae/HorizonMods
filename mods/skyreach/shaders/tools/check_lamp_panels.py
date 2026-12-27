#!/usr/bin/env python3
"""Measure the wall above bars, trapdoors and doors in the Skyreach slit test."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageChops, ImageStat

from check_lamps import patch


def check(folder):
    # The upper row of a door occupies part of the ordinary slit test patch.
    wall = (650, 253, 1034, 312)
    above_door = (684, 205, 988, 255)

    def gain_at(box, empty):
        def level(scene):
            return ImageStat.Stat(patch(folder / f"{scene}.png", box)).mean[0]

        stone = level("stone")
        span = level(empty) - stone
        if span < 20:
            raise SystemExit(f"Too little light through {empty}")

        def gain(scene, low, high):
            value = (level(scene) - stone) / span
            print(f"{scene}: {value:.1%} of the empty opening's brightness gain")
            if not low <= value <= high:
                raise SystemExit(f"Check {scene}, expected {low:.0%} to {high:.0%}")
            return value

        return gain

    slit = gain_at(wall, "air")
    bars = slit("bars", 0.40, 0.90)
    slit("copper", 0.40, 0.90)
    slit("pane", 0.90, 1.10)

    # A blue pane should pass the lantern's blue component while absorbing green.
    def rgb(name):
        return ImageStat.Stat(patch(folder / f"{name}.png", wall, "RGB")).mean

    stone, clear, blue = map(rgb, ("stone", "pane", "blue"))
    if (blue[2] - stone[2] < 0.75 * (clear[2] - stone[2]) or
            blue[1] - stone[1] > 0.50 * (clear[1] - stone[1])):
        raise SystemExit(f"Check the blue pane above the slit, got {blue} against {clear}")
    for name in ("tinted", "solid", "rear"):
        slit(name, -0.10, 0.10)
    for name in ("oak", "iron"):
        slit(name, 0.15, 0.60)
    for name in ("flat", "top"):
        slit(name, 0.65, 1.05)
    for name in ("again", "wet", "dry"):
        slit(name, bars - 0.08, bars + 0.08)

    reference = patch(folder / "bars.png", wall)
    for name in ("still0", "still1", "still2", "still3", "return"):
        shot = patch(folder / f"{name}.png", wall)
        diff = ImageStat.Stat(ImageChops.difference(reference, shot)).mean[0]
        print(f"{name}: mean absolute change {diff:.2f}/255")
        if diff > 4:
            raise SystemExit(f"Unstable light above the bars in {name}")

    door = gain_at(above_door, "wide")
    for name in ("door", "shut"):
        door(name, -0.10, 0.10)
    left = door("left", 0.35, 1.05)
    right = door("right", 0.35, 1.05)
    if abs(left - right) > 0.10:
        raise SystemExit("Check the two hinge directions")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
