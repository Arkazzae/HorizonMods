#!/usr/bin/env python3
"""Check star shapes in HUD-free 1600 × 900 night sky captures."""
import argparse
from pathlib import Path
from statistics import quantiles

from PIL import Image, ImageChops, ImageFilter


def aspect_ratios(path):
    with Image.open(path) as image:
        light = image.convert("L")
    if light.size != (1600, 900):
        raise SystemExit(f"{path} needs a 1600 × 900 capture")
    # Subtract the broad aurora and cloud glow before finding connected
    # bright patches. Ignore the moon, isolated noise and clipped stars.
    residual = ImageChops.subtract(light, light.filter(ImageFilter.GaussianBlur(4)))
    width, height = light.size
    points = {(i % width, i // width) for i, v in enumerate(residual.tobytes()) if v > 28}
    while points:
        stack = [points.pop()]
        group = []
        while stack:
            x, y = stack.pop()
            group.append((x, y))
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    point = (x + dx, y + dy)
                    if point in points:
                        points.remove(point)
                        stack.append(point)
        if not 4 <= len(group) <= 120:
            continue
        xs, ys = zip(*group)
        if min(xs) < 5 or min(ys) < 5 or max(xs) >= width - 5 or max(ys) >= height - 5:
            continue
        w, h = max(xs) - min(xs) + 1, max(ys) - min(ys) + 1
        if max(w, h) <= 32:
            yield max(w, h) / min(w, h)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frames", type=Path, nargs="+")
    for path in parser.parse_args().frames:
        ratios = list(aspect_ratios(path))
        if len(ratios) < 40:
            raise SystemExit(f"{path} has too few visible stars. Use a clearer night.")
        p90 = quantiles(ratios, n=10)[-1]
        print(f"{path.name}  {len(ratios)} stars  p90 aspect ratio {p90:.2f}")
        if p90 >= 2.0:
            raise SystemExit(f"Elongated stars in {path}")


if __name__ == "__main__":
    main()
