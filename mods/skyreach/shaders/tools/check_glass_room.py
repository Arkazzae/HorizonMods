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

    # Dyed daylight is pale. Measure how far it moves a wall from its colour under clear glass.
    def lean(a, b, channel):
        a, b = ((3 * c[channel] - sum(c)) / 2 for c in (a, b))
        return a - b

    plain, red, split, repeat, clear = map(load, ("plain", "red", "split", "repeat", "clear"))
    for x, y, h in ((170, 342, 52), (640, 350, 52), (1100, 340, 52), (640, 228, 20)):
        cast = lean(patch(red, x, y, h=h), patch(plain, x, y, h=h), 0)
        print(f"Red roof moves {x},{y} by {cast:.1f}")
        if cast < 9:
            raise SystemExit("The red cast did not reach a wall or the ceiling")
        for a, b in ((plain, clear), (split, repeat)):
            if change(patch(a, x, y, h=h), patch(b, x, y, h=h)) > 6:
                raise SystemExit("The cast flickers or remains after clearing the roof")

    left, middle, right = (lean(patch(split, x, 350), patch(plain, x, 350), channel)
                           for x, channel in ((170, 2), (640, 1), (1100, 0)))
    print(f"Split roof, blue {left:.1f}, green in the middle {middle:.1f}, red {right:.1f}")
    if left < 7 or right < 9 or middle > -3:
        raise SystemExit("Check the blue, violet and red overlap on the walls")

    # Divide by the same floor under clear glass. That leaves the dye alone,
    # so a white rim shows even in the shadow of the frame.
    floor, bare = load("floor"), load("floor_clear")
    for y in (330, 440, 470):
        dye = []
        for x in range(224, 1056, 8):
            a, b = patch(floor, x, y, 8, 8), patch(bare, x, y, 8, 8)
            dye.append((a[0] / b[0]) / (a[2] / b[2]))
        jump = max(abs(a - b) for a, b in zip(dye, dye[1:]))
        seam = sum(0.94 < d < 1.08 for d in dye)
        print(f"Red to blue on the floor at {y}, {min(dye):.2f} to {max(dye):.2f}, step {jump:.2f}, seam {8 * seam} px")
        if jump > 0.16 or seam > 10 or max(dye[:48]) > 0.94 or min(dye[-40:]) < 1.08:
            raise SystemExit("Check the seam or white rim on the floor")

    window, side = map(load, ("window", "side"))
    for x, y, least in ((808, 352, 3), (640, 590, 1.5), (640, 213, 0.7)):
        _, green, blue = patch(side, x, y)
        _, g, b = patch(window, x, y)
        gain = green - blue - (g - b)
        print(f"Side window moves {x},{y} by {gain:.1f}")
        if gain < least:
            raise SystemExit(f"Side window missed {x},{y}")

    # The dim side of this wall crosses the last sky-lit vertex.
    # A sudden change in ambient occlusion exposes the triangle diagonal.
    strip = [patch(side, x, 470, 4, 4) for x in range(450, 546, 4)]
    seam = max(change(a, b) for a, b in zip(strip, strip[1:]))
    print(f"Largest channel step along the shaded wall {seam:.1f}/255")
    if seam > 2.5:
        raise SystemExit("Sharp seam where side lighting fades out")

    neutral, wall, joined = (patch(load(name), 808, 352) for name in ("neutral", "wall", "joined"))
    if change(neutral, wall) > 6 or lean(joined, neutral, 0) < 9:
        raise SystemExit("The partition must stop the tint until it is removed")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
