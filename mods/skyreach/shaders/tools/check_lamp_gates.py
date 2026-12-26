#!/usr/bin/env python3
"""Check light reaching the wall above fences and gates in the slit test."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageStat

from check_lamps import patch


def check(folder):
    def level(name):
        return ImageStat.Stat(patch(folder / f"{name}.png", (650, 253, 1034, 312))).mean[0]

    dark = level("stone")
    span = level("air") - dark
    if span < 20:
        raise SystemExit("The unobstructed lamp did not light the wall")
    gains = {}
    for scene in ("fence", "closed", "opened", "again", "side"):
        gains[scene] = (level(scene) - dark) / span
        print(f"{scene}: {gains[scene]:.1%} of the empty slit's brightness gain")
    for scene in ("fence", "closed"):
        if not 0.25 < gains[scene] < 0.85:
            raise SystemExit(f"Check the gaps between rails in {scene}")
    if min(gains["opened"], gains["side"]) - gains["closed"] < 0.05:
        raise SystemExit("Opening or turning the gates did not let more light through")
    if abs(gains["closed"] - gains["again"]) > 0.06:
        raise SystemExit("Closing the gates did not restore their shadow")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
