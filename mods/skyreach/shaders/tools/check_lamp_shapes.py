#!/usr/bin/env python3
"""Measure light reaching the camera side of the slit in the Skyreach test guide."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageStat

from check_lamps import patch


def check(folder):
    # Stay on the white wall above the slit, away from the visible lamp.
    def level(name):
        return ImageStat.Stat(patch(folder / f"{name}.png", (650, 253, 1034, 312))).mean[0]

    dark = level("solid")
    span = level("open") - dark
    if span < 20:
        raise SystemExit("The open slit did not light the wall")

    def gain(name):
        value = (level(name) - dark) / span
        print(f"{name}: {value:.1%} of the open slit's brightness gain")
        return value

    for name in ("closed", "opposite", "double"):
        if abs(gain(name)) > 0.12:
            raise SystemExit(f"Light passed through the {name} barrier")
    for name in ("bottom", "top", "aligned", "wet"):
        if not 0.15 < gain(name) < 0.85:
            raise SystemExit(f"Check the opening beside the {name} slabs")
    stairs = gain("stairs")
    if not 0.04 < stairs < 0.65:
        raise SystemExit("Check light passing through the east-facing stairs")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
