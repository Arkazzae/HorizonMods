#!/usr/bin/env python3
"""Check cloud updates behind a wall, through glass and through one opening."""
from argparse import ArgumentParser
import json
from pathlib import Path
from statistics import median

from PIL import ImageChops, ImageStat

from check_lamps import patch


def measure(folder, scene):
    samples = [json.loads((folder / f"{scene}{i}.json").read_text()) for i in range(3)]
    if min(s["avg_fps"] for s in samples) < 60:
        raise SystemExit("Use a steady 60 FPS or higher to exercise covered views")
    ms = median(s["shader_passes"]["cloud_view.wgsl"] for s in samples)
    print(f"{scene} cloud view {ms:.4f} ms")
    return ms


def check(folder):
    # Compare against both openings. A dark camera can still see the sky.
    room = measure(folder, "room")
    glass = measure(folder, "glass")
    hole = measure(folder, "hole")
    if room <= 0 or room > 0.65 * min(glass, hole):
        raise SystemExit("Expected cheaper clouds only behind the solid wall")

    # The blue channel stays bright even when a white cloud crosses the hole.
    for scene, box in (("glass", (660, 385, 1060, 660)), ("hole", (839, 496, 889, 526))):
        wall, sky = [patch(folder / f"{name}.png", box, "RGB") for name in ("room", scene)]
        gain = ImageStat.Stat(sky).mean[2] - ImageStat.Stat(wall).mean[2]
        print(f"{scene} blue gain {gain:.1f}/255")
        if gain < 25:
            raise SystemExit(f"Sky missing through {scene}")


def check_reveal(folder):
    for first, later, box in (
        ("return", "settled", (660, 430, 1060, 730)),
        ("hole-fast", "hole", (839, 496, 889, 526)),
        ("above-fast", "above", (670, 360, 1070, 620)),
    ):
        a, b = [patch(folder / f"{name}.png", box, "RGB") for name in (first, later)]
        change = ImageStat.Stat(ImageChops.difference(a, b)).mean[2]
        print(f"{first} mean absolute change in blue {change:.1f}/255")
        if ImageStat.Stat(a).mean[2] < 160 or change > 25:
            raise SystemExit(f"Missing or unstable sky in {first}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, help="timings and screenshots at each opening")
    parser.add_argument("--reveal", type=Path, help="paired early and settled views")
    args = parser.parse_args()
    check(args.folder)
    if args.reveal:
        check_reveal(args.reveal)
