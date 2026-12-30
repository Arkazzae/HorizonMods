#!/usr/bin/env python3
"""Check the first two seconds of the dry-platform export in TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter


def chroma(path):
    with Image.open(path) as image:
        if image.size != (1280, 720):
            raise SystemExit(f"{path} must be 1280 by 720 pixels")
        # Exclude the sky and snow outside the platform.
        red, _, blue = image.crop((338, 50, 942, 667)).convert("RGB").split()
    return ImageChops.subtract(blue, red, 1, 128)


def footprint(current, dry):
    # In shade the stone itself can be blue. Measure the colour change
    # against the dry frame and suppress isolated dither pixels.
    change = ImageChops.subtract(current, dry).filter(ImageFilter.BoxBlur(2))
    mask = change.point(lambda v: 255 if v > 4 else 0)
    box = mask.getbbox()
    if not box:
        return 0, 0
    left, top, right, bottom = box
    width = right - left
    return width, mask.histogram()[255] / (width * (bottom - top))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    folder = parser.parse_args().export
    dry = chroma(folder / "frame_000012.png")
    frames = [footprint(chroma(folder / f"frame_{i:06}.png"), dry) for i in range(17, 111)]
    if frames[0][0] or frames[-1][0] < 460:
        raise SystemExit("Expected dry stone followed by a full pool")
    # A block spans about 60 pixels here. The old source flashed for
    # one frame before shrinking, then added whole rows on each tick.
    jump = max(abs(a[0] - b[0]) for a, b in zip(frames, frames[1:]))
    print(f"Largest change of width {jump} px per frame")
    if jump > 35:
        raise SystemExit("Check for a source cube or a sudden step at the front")
    # Disconnected fragments expand the bounding box but leave most of
    # it empty. Highlights hide some water even on a continuous sheet.
    for i, (width, fraction) in enumerate(frames, start=17):
        if width > 110 and fraction < 0.46:
            raise SystemExit(f"Check frame {i} for isolated fragments or a cross")


if __name__ == "__main__":
    main()
