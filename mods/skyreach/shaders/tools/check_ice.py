#!/usr/bin/env python3
"""Check a stationary underwater export for a moving sky inside the ice."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import mean

from PIL import Image, ImageChops, ImageStat


def changes(folder):
    # Allow exposure and temporal history to settle after a camera cut.
    frames = sorted(folder.glob("frame_*.png"))[12:]
    if len(frames) < 20:
        raise SystemExit(f"{folder} needs at least 32 frames")
    previous = None
    for path in frames:
        with Image.open(path) as image:
            w, h = image.size
            crop = image.crop((w // 8, h // 8, w - w // 8, h - h // 8)).convert("L")
        if previous is None:
            if ImageStat.Stat(crop).stddev[0] < 6:
                raise SystemExit(f"{path} lacks visible detail")
        else:
            if crop.size != previous.size:
                raise SystemExit("Capture every frame at the same resolution")
            delta = ImageChops.difference(crop, previous)
            # Individual suspended particles can cross the view. A moving
            # sun or cloud affects a much larger part of the ice at once.
            area = sum(delta.histogram()[12:]) / (crop.width * crop.height)
            yield ImageStat.Stat(delta).mean[0], area
        previous = crop


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("ice", type=Path)
    parser.add_argument("open_water", type=Path)
    args = parser.parse_args()
    delta, area = zip(*changes(args.ice))
    control, _ = zip(*changes(args.open_water))
    print(f"{len(delta)} pairs under ice, mean change {mean(delta):.3f}/255, "
          f"peak area changing by 12 or more {max(area):.3%}")
    print(f"Open water mean change {mean(control):.3f}/255")
    if mean(delta) > 0.9 or max(area) > 0.005:
        raise SystemExit("Ice flickers with a stationary camera")
    if mean(control) < mean(delta) * 1.5:
        raise SystemExit("Expected visible waves in the open water control")


if __name__ == "__main__":
    main()
