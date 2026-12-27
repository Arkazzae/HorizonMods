#!/usr/bin/env python3
"""Measure lamp noise after a turn and check the edge between wood and concrete."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter, ImageStat


def capture(folder, count):
    frames = sorted(folder.glob("frame_*.png"))
    if len(frames) != count:
        raise SystemExit(f"Expected {count} frames in {folder}")

    def frame(index):
        with Image.open(frames[index]) as shot:
            if shot.size != (960, 540):
                raise SystemExit("Capture at 960 × 540 and FOV 70")
            return shot.convert("L")

    return frame


def check_turns(folder):
    frame = capture(folder, 56)

    def floor(index):
        return frame(index).crop((313, 178, 647, 363))

    def grain(shot):
        # RMS catches isolated bright hits even if the mean barely changes.
        diff = ImageChops.difference(shot, shot.filter(ImageFilter.GaussianBlur(1)))
        return ImageStat.Stat(diff).rms[0]

    for start in (14, 28, 42):
        first = floor(start)
        settled = floor(start + 9)
        peak = max(grain(floor(i)) for i in range(start, start + 10))
        print(f"Frame {start} grain {grain(first):.2f}, peak {peak:.2f}, settled {grain(settled):.2f}")
        if peak > 6 or grain(first) > grain(settled) + 2:
            raise SystemExit("Check speckles through the trapdoors on the first frames")
        # Both views show white concrete. The ceiling has less falloff
        # towards the left edge, even as the exposure changes.
        def falloff(index):
            edge = frame(index).crop((15, 70, 95, 475))
            return ImageStat.Stat(floor(index)).mean[0] - ImageStat.Stat(edge).mean[0]

        now, later = (ImageStat.Stat(shot).mean[0] for shot in (first, settled))
        if now < 80 or falloff(start) - falloff(start - 1) < 12 or abs(later - now) > 10:
            raise SystemExit("Check the turn and brightness through the trapdoors")


def check_edge(folder):
    frame = capture(folder, 28)
    for index in (14, 15, 16):
        shot = frame(index)

        def strip(left, right):
            return ImageStat.Stat(shot.crop((left, 158, right, 388))).mean[0]

        wood, concrete = strip(525, 574), strip(597, 642)
        # Allow a pixel for camera jitter on either side of the joint.
        step = max(strip(x, x + 1) - strip(x + 1, x + 2) for x in range(583, 587))
        print(f"Frame {index} material contrast {wood - concrete:.1f}, sharpest step {step:.1f}")
        if wood - concrete < 45 or step < 0.7 * (wood - concrete):
            raise SystemExit("Lamp smoothing softened the concrete edge")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--edge", type=Path, help="second capture over the patterned floor")
    args = parser.parse_args()
    check_turns(args.folder)
    if args.edge:
        check_edge(args.edge)
