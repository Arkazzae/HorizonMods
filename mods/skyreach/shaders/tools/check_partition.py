#!/usr/bin/env python3
"""Check that a hidden panel cannot drown out a redstone torch beside a pool."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat

from check_lamps import patch


def check_spread(path, failures):
    # Red minus green isolates the redstone light from the grey concrete.
    def profile(bounds, size):
        area = patch(path, bounds, "RGB").resize(size, Image.Resampling.BOX)
        red, green, _ = area.split()
        return [r - g for r, g in zip(red.tobytes(), green.tobytes())]

    def jump(values, step):
        return max(abs(a - b) for a, b in zip(values, values[step:]))

    corner = profile((568, 358, 593, 400), (1, 1))[0]
    wall = jump(profile((580, 403, 1120, 417), (540, 1)), 6)
    front = jump(profile((731, 652, 817, 850), (1, 198)), 12)
    print(f"{path.stem} corner red excess: {corner}, wall step: {wall}, pool step: {front}")
    if corner < 6:
        failures.append(f"{path.stem} torch light stops before the corner")
    if wall > 6 or front > 9:
        failures.append(f"{path.stem} abrupt falloff on the wall or in front of the torch")


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    failures = []
    for surface in ("wet", "dry"):
        # The patch starts below the torch and stays clear of the glass.
        def sample(scene):
            path = folder / f"{surface}-{scene}.png"
            return ImageStat.Stat(patch(path, (705, 560, 1010, 830), "RGB")).mean

        reference = sample("torch")
        if surface == "dry" and reference[0] - reference[1] < 8:
            failures.append("No red torch light on the dry floor")
        for stage in ("six", "twelve", "twenty", "panel", "tint"):
            shift = max(abs(a - b) for a, b in zip(reference, sample(stage)))
            print(f"{surface}-{stage} largest channel shift: {shift:.2f}/255")
            if shift > 8:
                failures.append(f"{surface}-{stage} changed the torch light")
        gain = sample("glass")[1] - reference[1]
        print(f"{surface}-glass green channel gain: {gain:.2f}/255")
        if gain < 35:
            failures.append(f"{surface}-glass blocked the panel")
    for stage in ("torch", "six", "twelve", "twenty", "panel"):
        check_spread(folder / f"wet-{stage}.png", failures)
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
