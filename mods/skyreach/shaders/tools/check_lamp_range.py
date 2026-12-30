#!/usr/bin/env python3
"""Compare the same lit wall and pillar shadow from 18 camera distances."""
from argparse import ArgumentParser
from math import atan, degrees
from pathlib import Path
from subprocess import run
from time import sleep

from PIL import Image, ImageStat


DISTANCES = (8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28, 30, 32, 34)


def capture(folder, socket):
    folder.mkdir(parents=True, exist_ok=True)
    ctl = ["horizon-ctl", "--socket", str(socket)]
    for d in DISTANCES:
        # Match the wall's projection. A fixed FOV would move each sample
        # onto another brick or even the lamp face during the approach.
        fov = degrees(2 * atan(7 / d))
        pose = ["camera", "pose", "0.5", "174.5", str(8 - d), "0", "0", "--fov", str(fov)]
        run(ctl + pose, check=True, capture_output=True)
        sleep(1)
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

    return light((602, 260, 680, 471)), light((248, 221, 332, 444)), light((947, 221, 1031, 444))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--socket", help="capture the prepared scene before measuring")
    args = parser.parse_args()
    if args.socket:
        capture(args.folder, args.socket)
    bands = [samples(args.folder / f"{d}.png") for d in DISTANCES]
    for label, levels in zip(("shadow", "warm wall", "cool wall"), zip(*bands)):
        delta = max(levels) - min(levels)
        print(f"{label} range {min(levels):.1f}–{max(levels):.1f}, spread {delta:.1f}/255")
        if delta > 23:
            raise SystemExit(f"Camera distance changed the {label}")
    if any(min(warm, cool) < 110 or shade > 0.80 * min(warm, cool) for shade, warm, cool in bands):
        raise SystemExit("Expected two lit areas and a persistent shadow between them")


if __name__ == "__main__":
    main()
