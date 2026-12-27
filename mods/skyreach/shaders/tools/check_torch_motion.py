#!/usr/bin/env python3
"""Check torch shadows while moving sideways through the fence test room."""
import argparse
from itertools import pairwise
from pathlib import Path
from statistics import mean

from PIL import Image, ImageStat

from check_lamp_turn import capture


def slide():
    # Cross x=0 on the way out and back to force a light grid recenter.
    offsets = ([0] * 32 + list(range(1, 31)) + [30] * 8 + list(range(29, -31, -1))
               + [-30] * 8 + list(range(-29, 1)) + [0] * 12)
    return [(0.5 + x / 20, 174, -5.5, 0, 20) for x in offsets]


def sample(path):
    with Image.open(path) as image:
        if image.size != (640, 360):
            raise SystemExit("Capture at 640 × 360 and FOV 70")
        red = image.getchannel("R")
    # Keep the sample below the pig's feet, clear of the flames and the fence.
    floor = red.crop((64, 252, 576, 348)).resize((32, 6), Image.Resampling.BOX)

    # Compare both leg shadows with the floor just outside them.
    def strip(x):
        return ImageStat.Stat(red.crop((x - 6, 256, x + 6, 272))).mean[0]

    contrast = (strip(264) + strip(376) - strip(296) - strip(344)) / 2
    return floor.tobytes(), contrast


def difference(a, b):
    return max(abs(x - y) for x, y in zip(a, b))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scene", choices=["open", "half", "entity", "crowd"])
    parser.add_argument("--rt", action="store_true", help="require the pig to cast a shadow")
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--socket", type=Path)
    source.add_argument("--export", type=Path)
    args = parser.parse_args()
    poses = slide()
    folder = args.export or capture(args.socket, args.scene, poses)
    files = sorted(folder.glob("frame_*.png"))
    if len(files) != len(poses):
        raise SystemExit(f"Expected {len(poses)} frames in {folder}")
    floors, shadows = zip(*(sample(f) for f in files))
    still = max(difference(a, b) for a, b in pairwise(floors[10:32]))
    seen = {}
    change = 0
    for pose, floor in zip(poses[31:], floors[31:]):
        if pose in seen:
            change = max(change, difference(floor, seen[pose]))
        else:
            seen[pose] = floor
    print(f"{args.scene} peak step at rest {still}/255, on return {change}/255")
    if max(floors[25]) < 45 or still > 4 or change > 8:
        raise SystemExit("Torch light missing or unstable on the floor")
    if args.rt and args.scene in ("entity", "crowd"):
        contrast = mean(shadows[10:32])
        print(f"Red drop in the shadows of the legs {contrast:.2f}/255")
        if contrast < 5:
            raise SystemExit("The live rays lost the shadow below the pig")


if __name__ == "__main__":
    main()
