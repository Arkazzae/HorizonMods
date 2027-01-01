#!/usr/bin/env python3
"""Compare a wall in sight of a lamp and one that hides a lamp while the camera crosses the edge of the lamp map."""
from argparse import ArgumentParser
from math import atan, degrees
from pathlib import Path
from subprocess import run
from time import sleep

from PIL import Image, ImageStat


DISTANCES = range(20, 55, 2)


def capture(folder, socket):
    folder.mkdir(parents=True, exist_ok=True)
    ctl = ["horizon-ctl", "--socket", str(socket)]
    for d in DISTANCES:
        # The wall keeps its size on screen, so every sample stays on the same blocks.
        fov = degrees(2 * atan(7 / d))
        pose = ["camera", "pose", "0.5", "255", str(9 - d), "0", "0", "--fov", str(fov)]
        run(ctl + pose, check=True, capture_output=True)
        sleep(1.5)
        run(ctl + ["screenshot", str((folder / f"{d}.png").resolve())], check=True, capture_output=True)


def samples(path):
    with Image.open(path) as image:
        if image.width * 9 != image.height * 16:
            raise SystemExit(f"{path} requires a 16:9 view")
        gray = image.convert("L")
        scale = gray.width / 1280

    def light(rect):
        area = gray.crop(tuple(round(v * scale) for v in rect))
        return ImageStat.Stat(area).mean[0]

    return light((589, 232, 691, 334)), light((306, 283, 409, 386))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--socket", help="capture the prepared scene before measuring")
    args = parser.parse_args()
    if args.socket:
        capture(args.folder, args.socket)
    lit, hidden = zip(*(samples(args.folder / f"{d}.png") for d in DISTANCES))
    print("lamp in sight", " ".join(f"{v:.0f}" for v in lit))
    print("lamp behind the wall", " ".join(f"{v:.0f}" for v in hidden))
    for label, levels in (("lit wall", lit), ("dark wall", hidden)):
        step = max(abs(a - b) for a, b in zip(levels, levels[1:]))
        print(f"{label}: largest change between two places {step:.1f}/255")
        if step > 25:
            raise SystemExit(f"The {label} changes at once")
    # The map knows the wall up to 38 blocks away. Rays alone must not light it any more than that.
    edge = DISTANCES.index(38)
    if max(hidden[edge + 1:]) > hidden[edge] + 6:
        raise SystemExit("Light comes through the wall")

if __name__ == "__main__":
    main()
