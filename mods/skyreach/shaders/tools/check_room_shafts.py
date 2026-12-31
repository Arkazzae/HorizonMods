#!/usr/bin/env python3
"""Follow the beams of a stained window while the camera walks up a long hall."""
from argparse import ArgumentParser
from math import cos, radians, sin, tan
from pathlib import Path

from PIL import Image, ImageStat

EYES = [-26 + 5.25 * i for i in range(9)]


def on_screen(eye, point, pitch=-6, fov=70):
    """Pixel of a 1280 × 720 shot that looks along +X from (eye, 174, 0)."""
    x, y, z = (a - b for a, b in zip(point, (eye, 174, 0)))
    tilt = radians(-pitch)
    ahead, up = x * cos(tilt) + y * sin(tilt), y * cos(tilt) - x * sin(tilt)
    scale = 360 / tan(radians(fov / 2)) / ahead
    return round(640 + z * scale), round(360 - up * scale)


def check(folder):
    def red(shot, eye, z):
        x, y = on_screen(eye, (30.9, 173, z))
        return ImageStat.Stat(shot.crop((x - 5, y - 5, x + 5, y + 5))).mean[0]

    # The wall below the window never faces the sun. What it gains over
    # the wall on either side is light in the air in front of it. Both
    # lie in the same shot, so exposure and fog cancel out.
    def walk(name):
        beam, wall = [], []
        for i, eye in enumerate(EYES):
            with Image.open(folder / f"{name}{i}.png") as image:
                shot = image.convert("RGB").resize((1280, 720))
            wall.append((red(shot, eye, -6.5) + red(shot, eye, 6.5)) / 2)
            beam.append(red(shot, eye, 0) - wall[-1])
        return beam, wall

    beam, _ = walk("open")
    print("Beam below the window", *map(round, beam))
    if min(beam[:4]) < 25:
        raise SystemExit("The beam is missing from the far end of the hall")
    if max(abs(a - b) for a, b in zip(beam, beam[1:])) > 22:
        raise SystemExit("The beam jumps as the camera moves")

    beam, wall = walk("sealed")
    print("Sealed hall, beam", *map(round, beam), "and wall", *map(round, wall))
    if max(map(abs, beam)) > 4 or max(wall[3:]) > 40:
        raise SystemExit("The sealed hall is not dark")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
