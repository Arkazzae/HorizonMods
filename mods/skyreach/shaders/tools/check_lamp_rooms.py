#!/usr/bin/env python3
"""Check how much a second room changes the light from a lantern."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageStat

from check_lamps import patch


def check_room(folder, lamp):
    failures = []
    for surface, box in (
        ("wall", (651, 285, 1077, 525)),
        ("floor", (560, 717, 1168, 861)),
        ("ceiling", (588, 45, 1140, 128)),
    ):
        def sample(scene):
            return ImageStat.Stat(patch(folder / f"{lamp}-{scene}.png", box, "RGB")).mean

        reference = sample("alone")
        red, _, blue = reference
        contrast = red - blue if lamp == "lantern" else blue - red
        if contrast < 25:
            failures.append(f"{lamp} lost its colour on the {surface}")

        def shift(scene):
            return max(abs(a - b) for a, b in zip(reference, sample(scene)))

        hidden = max(shift(scene) for scene in ("single", "panel", "tint", "closed"))
        clear = shift("clear")
        print(f"{lamp} {surface}: hidden {hidden:.2f}/255, clear {clear:.2f}/255")
        if hidden > 12:
            failures.append(f"Hidden lamps changed the {surface} beside the {lamp}")
        if clear < 35:
            failures.append(f"Glass stopped the panel lighting the {surface} beside the {lamp}")
    # The centre of the rear wall catches the light from the whole panel.
    # A row of emitters shadowing its neighbours leaves a vertical stripe.
    window = folder / f"{lamp}-clear.png"
    left = ImageStat.Stat(patch(window, (845, 261, 857, 449), "RGB")).mean
    right = ImageStat.Stat(patch(window, (871, 261, 883, 449), "RGB")).mean
    seam = max(abs(a - b) for a, b in zip(left, right))
    print(f"{lamp} clear window, rear wall step: {seam:.2f}/255")
    if seam > 6:
        failures.append(f"Hard boundary on the rear wall beside the {lamp}")
    return failures


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    failures = check_room(folder, "lantern") + check_room(folder, "soul_lantern")
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
