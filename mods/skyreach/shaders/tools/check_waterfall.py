#!/usr/bin/env python3
"""Track descending water in the front views from Skyreach's TESTING.md."""
from argparse import ArgumentParser
from collections import deque
from pathlib import Path
from statistics import median, quantiles

from PIL import Image, ImageChops, ImageFilter, ImageStat


def read(path):
    with Image.open(path) as image:
        if image.size != (1280, 720):
            raise SystemExit(f"{path} must be 1280 by 720 pixels")
        return image.convert("L")


def step_edges(frames):
    """Measure departures from the local slope on either side of the cascade."""
    # Clear water takes on the colour of the rock. Use variations over
    # time to find the moving edge, including the thin film over stone.
    samples = iter(frames)
    low = high = next(samples)
    for frame in samples:
        low = ImageChops.darker(low, frame)
        high = ImageChops.lighter(high, frame)
    span = ImageChops.subtract(high, low).filter(ImageFilter.BoxBlur(1))
    data = span.tobytes()
    # In shade even a full sheet can move by only six grey levels.
    # Measure contrast between the rocks, clear of the two margins.
    signal = ImageStat.Stat(span.crop((160, 0, 400, span.height))).median[0]
    noise = min(6, max(3, signal // 2))
    left, right = [], []
    for start in range(0, len(data), span.width):
        row = data[start:start + span.width]
        # A cloud can reach one side before the other. Compare each
        # edge against its own dry treads in the same row.
        for side, samples in ((left, row), (right, row[::-1])):
            threshold = median(samples[:28]) + noise
            first = next((i for i, v in enumerate(samples) if v >= threshold), None)
            if first is None:
                raise SystemExit("Expected a visible cascade across the full height of the strip")
            side.append(first)

    def deviation(edge):
        # Ignore isolated flecks, then compare the centre to a chord
        # spanning 16 rows. A steady slope has zero error at any angle.
        line = [median(edge[i:i + 5]) for i in range(len(edge) - 4)]
        gaps = [abs(b - (a + c) / 2) for a, b, c in zip(line, line[8:], line[16:])]
        return quantiles(gaps, n=20)[-1]

    return deviation(left), deviation(right)


def displacement(first, second, y, bounds):
    left, right, height = bounds
    patch = first.crop((left, y, right, y + height))

    def error(offset):
        candidate = second.crop((left, y + offset, right, y + offset + height))
        return ImageStat.Stat(ImageChops.difference(patch, candidate)).mean[0]

    # Include stationary and upward motion so a frozen or reversed sheet fails.
    return min(range(-24, 25), key=lambda dy: (error(dy), abs(dy)))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    scene = parser.add_mutually_exclusive_group()
    scene.add_argument("--steps", action="store_true", help="check the short cascade and its wake")
    scene.add_argument("--bend", action="store_true", help="follow the narrow stream in the seed 815 ravine")
    args = parser.parse_args()
    folder = args.export
    # Stay between the two rocks that obscure the lower part of the steps.
    bounds = (471, 635, 38) if args.steps else (540, 740, 62)
    # On a tall fall, keep the lower patch below the refracted horizon
    # and above the spray, including the search margin of 24 pixels.
    bands = (282, 349, 409, 463, 488, 523, 548) if args.steps else (210, 445)
    patches = [(y, bounds) for y in bands]
    if args.bend:
        # Stay inside the moving shoulders as the stream turns around the ledge.
        centres = ((40, 713), (132, 675), (224, 660), (313, 690),
                   (394, 700), (482, 700), (570, 700), (649, 700))
        patches = [(y, (x - 34, x + 34, 38)) for y, x in centres]
    motion = [[] for _ in patches]
    previous = read(folder / "frame_000012.png")
    edges = []
    # Stop above the nearer block on the left.
    strip = (250, 305, 970, 489)
    window = deque(maxlen=12)
    if args.steps:
        window.append(previous.crop(strip))
    last_change = None
    for index in range(13, 48):
        current = read(folder / f"frame_{index:06}.png")
        if args.steps:
            window.append(current.crop(strip))
            if len(window) == window.maxlen:
                edges.append(step_edges(window))
        # A transparent sheet shows the fixed rock and sky behind it.
        # Removing the static image keeps those edges from winning at zero.
        change = ImageChops.subtract(current, previous, 1, 128)
        if last_change is not None:
            for samples, (y, patch) in zip(motion, patches):
                samples.append(displacement(last_change, change, y, patch))
        last_change = change
        previous = current
    speeds = list(map(median, motion))
    if args.bend:
        print("Median descent around the bend in pixels per frame", speeds)
        if min(speeds) <= 0 or speeds[-1] <= speeds[2]:
            raise SystemExit("Expected continuous downhill flow and acceleration below the ledge")
        return
    if args.steps:
        print("Median descent from crest to wake in pixels per frame", speeds)
        if min(speeds) <= 0 or any(abs(a - b) > 2 for a, b in zip(speeds, speeds[1:])):
            raise SystemExit("Check for reversed motion or a sudden speed change at the last tread")
        left, right = map(median, zip(*edges))
        print(f"Median edge deviation in pixels, left {left:.2f}, right {right:.2f}")
        if max(left, right) > 3.5:
            raise SystemExit("Check for repeated notches along the sides of the cascade")
        return
    top, bottom = speeds
    print(f"Median descent in pixels per frame, upper {top}, lower {bottom}")
    if top <= 0 or bottom < top + 2:
        raise SystemExit("Expected the strands to fall faster near the pool")


if __name__ == "__main__":
    main()
