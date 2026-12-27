#!/usr/bin/env python3
"""Compare the torch shadow at matching wave phases in the pool exports."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import mean

from PIL import Image, ImageStat


def samples(folder):
    frames = sorted(folder.glob("frame_*.png"))
    if len(frames) != 210:
        raise SystemExit(f"Expected 210 frames in {folder}")
    # Discard one second while the temporal filter settles.
    for path in frames[30:]:
        with Image.open(path) as image:
            if image.size != (640, 360):
                raise SystemExit("Capture at 640 × 360 and FOV 70")
            shadow = image.crop((254, 210, 310, 264)).convert("RGB")
            wall = image.crop((220, 100, 460, 160)).convert("RGB")
            strip = image.crop((271, 241, 303, 315)).convert("RGB")
        # Follow the red light from the shadow of the pedestal into
        # the lit water. Average across each row before differencing.
        red, green, _ = strip.split()
        rows = [r - g for r, g in zip(red.tobytes(), green.tobytes())]
        profile = [mean(rows[i:i + strip.width]) for i in range(0, len(rows), strip.width)]
        step = max(abs(a - b) for a, b in zip(profile, profile[5:]))
        contrast = mean(profile[20:28]) - mean(profile[:6])
        yield ImageStat.Stat(shadow).mean + ImageStat.Stat(wall).mean, step, contrast


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--rt", action="store_true", help="require a traced pedestal shadow")
    args = parser.parse_args()
    reference = list(samples(args.folder / "torch"))
    failures = []
    for scene in ("torch", "twelve", "panel", "tint"):
        frames = reference if scene == "torch" else list(samples(args.folder / scene))
        change = max(abs(a - b) for (ref, _, _), (current, _, _) in zip(reference, frames)
                     for a, b in zip(ref, current))
        step = max(row[1] for row in frames)
        contrast = mean(row[2] for row in frames)
        print(f"{scene} colour change {change:.2f}, largest step {step:.2f}, shadow contrast {contrast:.2f}")
        if mean(rgb[0] - rgb[1] for rgb, _, _ in frames) < 8:
            failures.append(f"{scene} missing redstone light on the water")
        if change > 3:
            failures.append(f"{scene} hidden lights changed the torch shadow or wall")
        if step > 9:
            failures.append(f"{scene} hard edge across the water")
        if args.rt and contrast < 4:
            failures.append(f"{scene} missing shadow below the torch")
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
