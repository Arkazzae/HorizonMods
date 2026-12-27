#!/usr/bin/env python3
"""Check the walls, ceiling and floor of the daylight glass room."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def load(name):
        with Image.open(folder / f"{name}.png") as image:
            return image.convert("RGB").resize((1280, 720))

    def patch(image, x, y, w=100, h=52):
        return ImageStat.Stat(image.crop((x - w // 2, y - h // 2, x + w // 2, y + h // 2))).mean

    def change(a, b):
        return max(abs(p - q) for p, q in zip(a, b))

    plain, red, split, repeat, clear = map(load, ("plain", "red", "split", "repeat", "clear"))
    for x, y, h in ((170, 342, 52), (640, 350, 52), (1100, 340, 52), (640, 228, 20)):
        r, g, b = patch(red, x, y, h=h)
        print(f"Red roof at {x},{y} gives {r:.1f} {g:.1f} {b:.1f}")
        if r - max(g, b) < 15:
            raise SystemExit("The red cast did not reach a wall or the ceiling")
        for a, b in ((plain, clear), (split, repeat)):
            if change(patch(a, x, y, h=h), patch(b, x, y, h=h)) > 6:
                raise SystemExit("The cast flickers or remains after clearing the roof")

    left, middle, right = (patch(split, x, 350) for x in (170, 640, 1100))
    if left[2] - left[0] < 35 or right[0] - right[1] < 20 or min(middle[0], middle[2]) < middle[1] + 8:
        raise SystemExit("Check the blue, violet and red overlap on the walls")

    floor = load("floor")
    row = [patch(floor, x, 330, 8, 24) for x in range(160, 1120, 8)]
    jump = max(change(a, b) for a, b in zip(row, row[1:]))
    print(f"Largest channel step across the floor {jump:.1f}/255")
    if jump > 18 or min(max(c) - min(c) for c in row) < 22:
        raise SystemExit("Check the seam or white rim on the floor")

    window, side = map(load, ("window", "side"))
    for x, y in ((808, 352), (640, 590), (640, 213)):
        _, green, blue = patch(side, x, y)
        _, g, b = patch(window, x, y)
        if green - blue < g - b + 7:
            raise SystemExit(f"Side window missed {x},{y}")

    # The dim side of this wall crosses the last sky-lit vertex.
    # A sudden change in ambient occlusion exposes the triangle diagonal.
    strip = [patch(side, x, 470, 4, 4) for x in range(450, 546, 4)]
    seam = max(change(a, b) for a, b in zip(strip, strip[1:]))
    print(f"Largest channel step along the shaded wall {seam:.1f}/255")
    if seam > 2.5:
        raise SystemExit("Sharp seam where side lighting fades out")

    neutral, wall, joined = (patch(load(name), 808, 352) for name in ("neutral", "wall", "joined"))
    if change(neutral, wall) > 6 or joined[0] - joined[1] < 20:
        raise SystemExit("The partition must stop the tint until it is removed")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
