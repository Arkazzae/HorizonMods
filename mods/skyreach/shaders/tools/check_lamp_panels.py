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


def check_wall(folder):
    def level(name, box=(564, 468, 1164, 504)):
        return ImageStat.Stat(patch(folder / f"{name}.png", box)).mean[0]

    # Diagonal rays here cross the join between two rows of upright
    # panels. A strip one block to either side misses that join.
    for name in ("north", "south", "iron"):
        near, far = [level(name, (564, y - 18, 1164, y + 18)) for y in (360, 612)]
        dip = (near + far) / 2 - level(name)
        print(f"{name} centre strip darkening {dip:.2f}/255")
        if dip > 5:
            raise SystemExit(f"Extra shadow at the joint in {name}")

    dark, bright = level("stone"), level("air")
    if bright - dark < 90 or max(abs(level(s) - dark) for s in ("solid", "rear", "ceiling")) > 5:
        raise SystemExit("Check the open and sealed references")
    single = level("north")
    if not dark + 10 < level("pair") < single - 15:
        raise SystemExit("The second layer should reduce the light without blocking it")
    if level("side") < single + 15:
        raise SystemExit("Turning panels edge-on should let more light through")
    if level("half", (404, 336, 604, 636)) < level("half", (1124, 336, 1324, 636)) + 20:
        raise SystemExit("The solid half of the partition lost its shadow")
    for name in ("bottom", "top"):
        if not dark + 25 < level(name) < level("sky") - 25:
            raise SystemExit(f"Check the horizontal panels in {name}")

    # The west view crosses the local lighting grid boundary at X 0.
    # Shift the sample with the same patch of floor under the camera.
    reference = patch(folder / "north.png", (564, 320, 1164, 654))
    for name in ("still0", "still1", "still2", "return", "west", "east", "home"):
        shift = {"west": -126, "east": 126}.get(name, 0)
        shot = patch(folder / f"{name}.png", (564 + shift, 320, 1164 + shift, 654))
        change = ImageStat.Stat(ImageChops.difference(reference, shot)).mean[0]
        print(f"{name} mean absolute change {change:.2f}/255")
        if change > 4:
            raise SystemExit(f"Unstable shadow in {name}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--wall", type=Path, help="trapdoor partition and ceiling views")
    args = parser.parse_args()
    check(args.folder)
    if args.wall:
        check_wall(args.wall)
