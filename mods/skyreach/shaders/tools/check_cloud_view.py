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


def check_high_room(folder):
    # The camera is above the lowest possible storm cloud but below
    # fair-weather clouds. A roof should still save work here.
    high = measure(folder, "high")
    gate = measure(folder, "gate")
    split = measure(folder, "split")
    if high <= 0 or high > 0.75 * gate:
        raise SystemExit("Full cloud updates continued behind a solid roof")
    if split <= high:
        raise SystemExit("Both side openings were treated as a solid wall")

    exposed = measure(folder, "exposed")
    if min(gate, split) >= exposed * 0.9:
        raise SystemExit("Small openings still cost as much as the entire sky")

    # The two bright gaps are on opposite sides of the screen.
    for box in ((616, 602, 664, 651), (1064, 602, 1112, 651)):
        def blue(name):
            return ImageStat.Stat(patch(folder / f"{name}.png", box, "RGB")).mean[2]

        values = [blue(name) for name in ("split", "split-fast", "split-return")]
        print(f"Window at {box[0]}, blue", *map(round, values))
        if min(values) < 150 or max(values) - min(values) > 30:
            raise SystemExit("Missing or unstable sky through a side opening")


def check_horizon(folder):
    frames = sorted(folder.glob("frame_*.png"))
    if len(frames) != 76:
        raise SystemExit("Expected 76 frames of the window opening")

    def blue(index, box):
        return ImageStat.Stat(patch(frames[index], box, "RGB")).mean[2]

    # Detect the opening on the clouds above the horizon. Chunk uploads can
    # delay the visible change by several frames after the fill command.
    sky = (605, 280, 1123, 535)
    wall = blue(17, sky)
    first = next((i for i in range(18, 38) if blue(i, sky) > wall + 30), None)
    if first is None or blue(60, sky) < blue(59, sky) + 30:
        raise SystemExit("Missing window opening or camera return")
    # Stay clear of the hill in the lower left of the window.
    horizon = (864, 624, 1107, 707)
    for start, end in ((first, 40), (60, 75)):
        reference = blue(end, horizon)
        low = min(blue(i, horizon) for i in range(start, end + 1))
        print(f"Frames {start}–{end}, horizon blue minimum {low:.1f}, settled {reference:.1f}")
        if reference < 165 or low < reference - 20:
            raise SystemExit("Room fog darkened the outdoor horizon")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", nargs="?", type=Path, help="timings and screenshots at each opening")
    parser.add_argument("--reveal", type=Path, help="paired early and settled views")
    parser.add_argument("--high", type=Path, help="timings and openings in the high room")
    parser.add_argument("--frames", type=Path, help="60 FPS horizon export")
    args = parser.parse_args()
    if not (args.folder or args.reveal or args.frames or args.high):
        parser.error("Provide timings, --reveal, --high or --frames")
    if args.folder:
        check(args.folder)
    if args.reveal:
        check_reveal(args.reveal)
    if args.high:
        check_high_room(args.high)
    if args.frames:
        check_horizon(args.frames)
