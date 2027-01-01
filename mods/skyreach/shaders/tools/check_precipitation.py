#!/usr/bin/env python3
"""Check moving drops and flakes in the fixed-camera pairs in TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median, quantiles

from PIL import Image, ImageChops, ImageFilter, ImageStat


def highlights(path):
    with Image.open(path) as frame:
        if frame.size != (1280, 720):
            raise SystemExit(f"{path} must be 1280 by 720 pixels")
        # Above the hills but below the cloud shelf and the edge of either roof.
        sky = frame.crop((260, 340, 1020, 380)).convert("L")
    # Reject the slow, broad changes in the clouds and exposure.
    return ImageChops.subtract(sky, sky.filter(ImageFilter.GaussianBlur(2)))


def moving(folder, name):
    a, b = (highlights(folder / f"{name}-{suffix}.png") for suffix in "ab")
    delta = ImageChops.difference(a, b)
    if name not in ("snow", "up", "whiteout"):
        # Backlit drops are faint. Require the change to span three rows
        # along the direction of fall to exclude isolated bright pixels.
        above = ImageChops.offset(delta, 0, 1)
        below = ImageChops.offset(delta, 0, -1)
        streak = ImageChops.darker(delta, ImageChops.darker(above, below))
        count = sum(streak.crop((0, 1, delta.width, delta.height - 1)).histogram()[4:])
    else:
        count = sum(delta.histogram()[6:])
    print(f"{name} has {count} moving highlight pixels")
    return count


def channel(folder, number):
    """Measure the lightning core against local cloud brightness."""
    with Image.open(folder / f"frame_{number:06d}.png") as frame:
        sky = frame.crop((100, 104, 930, 360)).convert("L")
    contrast = ImageChops.subtract(sky, sky.filter(ImageFilter.GaussianBlur(12))).tobytes()
    widths = []
    positions = set()
    for row in range(0, len(contrast), sky.width):
        band = contrast[row:row + sky.width]
        peak = max(band)
        if peak < 30:
            continue
        x = band.index(peak)
        positions.add(x)
        widths.append(sum(c > peak * 0.55 for c in band[max(0, x - 12):x + 13]))
    return len(widths), median(widths or [0]), len(positions)


def unbroken(folder, number):
    """The longest run of rows whose brightest points lie next to each other. A bolt is one line, raindrops are not."""
    with Image.open(folder / f"frame_{number:06d}.png") as frame:
        sky = frame.crop((100, 104, 930, 360)).convert("L")
    contrast = ImageChops.subtract(sky, sky.filter(ImageFilter.GaussianBlur(12))).tobytes()
    longest = run = 0
    last = None
    for row in range(0, len(contrast), sky.width):
        band = contrast[row:row + sky.width]
        x = band.index(max(band)) if max(band) >= 30 else None
        run = run + 1 if None not in (x, last) and abs(x - last) <= 6 else 0
        longest, last = max(longest, run), x
    return longest


def lightning(folder):
    # Allow for the render frame between selection and drawing, and the
    # game tick on which the summon command takes effect.
    rows, width, span = max(channel(folder, n) for n in range(73, 79))
    print(f"Strike crosses {rows} rows at a median width of {width} pixels in {span} columns")
    if rows < 160 or not 1 <= width <= 6 or span < 20:
        raise SystemExit("Check the shape and width of the ground strike")
    if max(unbroken(folder, n) for n in (68, 150)) > 40:
        raise SystemExit("Check for a lingering bolt or an unrelated strike in the capture")


def gust(folder):
    """Track the contrast of the spruce against the snow behind it on seed 24."""
    contrast = []
    for frame in sorted(folder.glob("frame_*.png"))[::10]:
        with Image.open(frame) as image:
            if image.size != (1280, 720):
                raise SystemExit("Capture the gust at 1280 by 720 pixels")
            tree = image.crop((150, 320, 294, 432)).convert("L")
        # Ignore isolated flakes and short lightning flashes.
        contrast.append(ImageStat.Stat(tree.filter(ImageFilter.GaussianBlur(2))).stddev[0])
    if len(contrast) < 36:
        raise SystemExit("Capture at least 12 seconds of the gust at 30 fps")
    levels = quantiles(contrast, n=10)
    print(f"Spruce contrast ranges from {levels[0]:.1f} to {levels[-1]:.1f} between deciles")
    if levels[-1] < 14 or levels[0] > levels[-1] * 0.65:
        raise SystemExit("Check that the spruce fades and returns between gusts")


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--strike", type=Path, help="30 fps lightning export from TESTING.md")
    parser.add_argument("--gust", type=Path, help="30 fps blizzard export from TESTING.md")
    args = parser.parse_args()
    folder = args.folder
    if args.strike:
        lightning(args.strike)
    if args.gust:
        gust(args.gust)
    counts = {name: moving(folder, name) for name in
              ("rain", "snow", "up", "whiteout", "glass", "roof", "desert", "clear")}
    if counts["rain"] < 24:
        raise SystemExit("Check near rain against the sky")
    if min(counts[name] for name in ("snow", "up", "whiteout")) < 120:
        raise SystemExit("Check falling snow at the horizon, directly overhead and in thunder")
    if max(counts[name] for name in ("glass", "roof", "desert", "clear")) > 18:
        raise SystemExit("Check for precipitation under cover or in dry air")


if __name__ == "__main__":
    main()
