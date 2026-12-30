#!/usr/bin/env python3
"""Follow three stone faces lit by submerged lichen on the seed 24 cave flight."""
from argparse import ArgumentParser
from math import cos, radians, sin, tan
from pathlib import Path
from subprocess import run
from time import sleep

from PIL import Image, ImageStat

STOPS = (490, 496, 500, 505, 508, 510, 514, 516, 520, 522)
YAW, PITCH = 268.79718, 11.55008
Y, Z = 23.75385, -1579.31726
FOV = 70


def capture(folder, socket):
    folder.mkdir(parents=True, exist_ok=True)
    ctl = ["horizon-ctl", "--socket", str(socket)]
    try:
        for x in STOPS:
            pose = ["camera", "pose", x + 0.23748, Y, Z, YAW, PITCH, "--fov", FOV]
            run(ctl + list(map(str, pose)), check=True, capture_output=True)
            sleep(1)
            run(ctl + ["screenshot", str((folder / f"{x}.png").resolve())], check=True)
    finally:
        run(ctl + ["camera", "off"], check=True)


def samples(folder, x):
    # Project the same part of each face as it grows on screen. The stone
    # faces lie in the plane x=547. Leave a margin around the block edges.
    angle, pitch = radians(270 - YAW), radians(PITCH)
    dx = 547 - (x + 0.23748)
    with Image.open(folder / f"{x}.png") as image:
        if image.size != (1705, 835):
            raise SystemExit("Expected the 1705 × 835 cave view")
        f = image.height / (2 * tan(radians(FOV / 2)))
        for y, z in ((24.5, -1579.5), (24.5, -1578.5), (23.5, -1579.5)):
            right = dx * sin(angle) + (z - Z) * cos(angle)
            forward = dx * cos(angle) - (z - Z) * sin(angle)
            up = (y - Y) * cos(pitch) + forward * sin(pitch)
            scale = f / (forward * cos(pitch) - (y - Y) * sin(pitch))
            u, v = image.width / 2 + right * scale, image.height / 2 - up * scale
            r = 0.4 * f / dx
            area = tuple(round(n) for n in (u - r, v - r, u + r, v + r))
            red, green, blue = ImageStat.Stat(image.crop(area).convert("RGB")).mean
            if green < max(red, blue) + 10:
                raise SystemExit(f"Lichen lost its green tint at x={x}, y={y}, z={z}")
            yield green


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--socket", help="capture the prepared scene before measuring")
    args = parser.parse_args()
    if args.socket:
        capture(args.folder, args.socket)
    route = [list(samples(args.folder, x)) for x in STOPS]
    for i, face in enumerate(zip(*route)):
        spread = max(face) - min(face)
        step = max(abs(a - b) for a, b in zip(face, face[1:]))
        print(f"Face {i + 1} green spread {spread:.1f}/255, largest step {step:.1f}/255")
        # Allow gradual loss of contrast in the cave mist.
        if spread > 20 or step > 7:
            raise SystemExit("Changing the camera distance changed a lichen pool")


if __name__ == "__main__":
    main()
