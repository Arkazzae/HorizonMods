#!/usr/bin/env python3
"""Check steady emitters and the timing of a flame on two surfaces."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import correlation, mean

from PIL import Image, ImageStat


def samples(folder):
    frames = sorted(folder.glob("frame_*.png"))
    if len(frames) != 324:
        raise SystemExit(f"Expected 324 frames at 30 FPS in {folder}")
    # Discard six seconds of exposure changes after the export starts.
    for path in frames[180:]:
        with Image.open(path) as image:
            if image.size != (640, 360):
                raise SystemExit("Capture at 640 × 360 and FOV 70")
            floor = image.crop((280, 220, 330, 285)).convert("RGB")
            wall = image.crop((160, 120, 190, 166)).convert("RGB")
            yield ImageStat.Stat(floor).mean, ImageStat.Stat(wall).mean


def excursion(series):
    return max(max(channel) - min(channel) for channel in zip(*series))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    failures = []
    for block in ("sea_lantern", "glowstone", "redstone_torch", "torch", "soul_lantern"):
        floor, wall = zip(*samples(folder / block))
        low = 65 if block == "redstone_torch" else 140
        if min(map(max, floor)) < low:
            failures.append(f"Missing light from {block}")
        spread = excursion(floor)
        print(f"{block} floor range {spread:.2f}/255, wall range {excursion(wall):.2f}/255")
        if block in ("torch", "soul_lantern"):
            # A single flame must brighten both surfaces at the same time.
            a, b = list(map(mean, floor)), list(map(mean, wall))
            if min(max(a) - min(a), max(b) - min(b)) < 0.3:
                failures.append(f"No visible flame variation from {block}")
                continue
            sync = correlation(a, b)
            print(f"{block} floor and wall correlation {sync:.3f}")
            if sync < 0.85:
                failures.append(f"{block} light moves across the room")
        elif max(spread, excursion(wall)) > 0.75:
            failures.append(f"{block} light pulses")
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
