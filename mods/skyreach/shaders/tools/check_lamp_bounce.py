#!/usr/bin/env python3
"""Check the shaded side of the L-shaped room in the Skyreach test guide."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

from check_lamps import patch


def check_corner(folder, lamp, channel):
    failures = []
    for surface, box in (
        ("divider", (550, 385, 628, 556)),
        ("floor", (656, 642, 760, 690)),
        ("ceiling", (705, 34, 847, 75)),
    ):
        def sample(scene):
            return ImageStat.Stat(patch(folder / f"{scene}.png", box, "RGB")).mean

        dark = sample("night")
        sealed = sample(f"{lamp}-sealed")
        closed = sample("closed")
        leak = max(abs(a - b) for shot in (sealed, closed) for a, b in zip(dark, shot))
        white = sample(f"{lamp}-white")
        black = sample(f"{lamp}-black")
        bounce = white[channel] - black[channel]
        print(f"{lamp} {surface}: sealed change {leak:.2f}/255, white minus black {bounce:.2f}/255")
        if leak > 6:
            failures.append(f"Light crossed a closed wall onto the {surface}")
        if bounce < 5 or black[channel] < dark[channel] + 4:
            failures.append(f"Missing {lamp} reflection on the {surface}")
        if lamp == "warm":
            red = sample("warm-red")
            if red[0] - black[0] < 3 or white[1] - red[1] < 4:
                failures.append(f"The red wall did not tint the {surface}")

    # The edge of the light crosses both patches. Exclude the actual
    # floor-wall and ceiling-wall seams from the adjacent pixel check.
    for surface, box in (
        ("ceiling", (700, 45, 1030, 143)),
        ("floor", (700, 565, 1030, 672)),
    ):
        size = box[2] - box[0], box[3] - box[1]
        area = patch(folder / f"{lamp}-turn.png", box).resize(size, Image.Resampling.BILINEAR)
        repeat = patch(folder / f"{lamp}-turn-1.png", box).resize(size, Image.Resampling.BILINEAR)
        shift = ImageStat.Stat(ImageChops.difference(area, repeat)).mean[0]
        width, height = area.size
        above = area.crop((0, 0, width, height - 1))
        below = area.crop((0, 1, width, height))
        step = ImageChops.difference(above, below).getextrema()[1]
        print(f"{lamp} {surface}: largest vertical step {step}/255, repeat change {shift:.2f}/255")
        if step > 36:
            failures.append(f"Hard step across the {surface} near the {lamp} lantern")
        if shift > 4:
            failures.append(f"Unstable {lamp} light on the {surface}")
    return failures


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    failures = check_corner(folder, "warm", 0) + check_corner(folder, "cool", 2)
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
