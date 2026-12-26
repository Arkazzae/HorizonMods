#!/usr/bin/env python3
"""Check that a hidden panel cannot drown out a redstone torch beside a pool."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageStat

from check_lamps import patch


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
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
