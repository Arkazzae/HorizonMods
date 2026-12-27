#!/usr/bin/env python3
"""Measure the wall and floor between redstone torches while a hidden panel switches on."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageStat


def samples(folder, name):
    frames = []
    for frame in range(2):
        with Image.open(folder / f"{name}{frame}.png") as image:
            if image.size != (1728, 972):
                raise SystemExit("Capture both frames at 1728 × 972 with FOV 70")
            frames.append(image.convert("RGB"))
    return Image.blend(*frames, 0.5)


def check(before, after, box):
    # A room average hides a narrow stripe between two light sources.
    # Stay clear of particles, posts and the torches themselves.
    x, y, right, bottom = box
    size = ((right - x) // 40, (bottom - y) // 40)
    patches = [image.crop(box).resize(size, Image.Resampling.BOX) for image in (before, after)]
    return max(hi for _, hi in ImageChops.difference(*patches).getextrema())


def torch_light(image, box):
    red, green, _ = ImageStat.Stat(image.crop(box)).mean
    return red - green


def fence_edge(image):
    # The four-block sampling cutoff crossed the middle of this shadow.
    peak = 0
    for x in (704, 784, 864, 944, 1024):
        strip = image.crop((x - 22, 705, x + 22, 900))
        red, green, _ = strip.resize((1, strip.height), Image.Resampling.BOX).split()
        profile = [r - g for r, g in zip(red.tobytes(), green.tobytes())]
        peak = max(peak, max(abs(a - b) for a, b in zip(profile, profile[7:])))
    return peak


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    failures = []
    floor = {}
    for scene in ("pair", "five", "bars", "oak", "single"):
        before = samples(folder, scene)
        after = samples(folder, scene + "P")
        if scene == "single":
            step = max(fence_edge(before), fence_edge(after))
            print(f"Fence shadow step over seven pixels {step}/255")
            if step > 5:
                failures.append("Hard edge across the shadow of the fence")
        # Test for light near the torches. The far corners of the
        # floor are in shade when a single torch stands behind a fence.
        for area, box, lit in (
            ("wall", (504, 128, 1224, 368), (744, 256, 984, 356)),
            ("floor", (344, 660, 1384, 940), (744, 660, 984, 740)),
        ):
            change = check(before, after, box)
            red = min(torch_light(image, lit) for image in (before, after))
            print(f"{scene} {area} max shift {change}/255, red excess {red:.2f}")
            if red < 8:
                failures.append(f"{scene} missing torch light on the {area}")
            if change > 8:
                failures.append(f"{scene} panel changed the {area}")
            if area == "floor":
                floor[scene] = red
    if not 0 < floor["oak"] < floor["bars"] < 0.9 * floor["five"]:
        failures.append("Expected the fence to block more light than the bars and both to cast shade")
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
