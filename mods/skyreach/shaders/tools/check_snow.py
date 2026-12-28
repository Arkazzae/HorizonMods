#!/usr/bin/env python3
"""Check the overhead snow field and the two-block bank in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter, ImageStat


def difference(a, b):
    return ImageStat.Stat(ImageChops.difference(a, b)).mean[0]


def check_field(top, shift):
    # A half-block move at height 4 and vertical FOV 70 projects to 87 pixels.
    def detail(image):
        # Remove exposure drift and individual crystal flashes.
        grey = image.convert("L")
        return ImageChops.subtract(
            grey.filter(ImageFilter.GaussianBlur(2)),
            grey.filter(ImageFilter.GaussianBlur(24)),
            offset=128,
        )

    field = detail(top).crop((260, 150, 1470, 830))
    texture = difference(field, Image.new("L", field.size, 128))
    if texture < 0.6:
        raise SystemExit(f"Flat snow field ({texture:.2f} levels of detail)")
    moved = detail(shift)
    aligned = difference(field, moved.crop((347, 150, 1557, 830)))
    fixed = difference(field, moved.crop((260, 150, 1470, 830)))
    print(f"Detail {texture:.2f}, change after camera correction {aligned:.2f} vs {fixed:.2f}")
    if aligned >= fixed * 0.55:
        raise SystemExit("Snow texture moved with the camera")


def check_bank(pair, single):
    # Red is much lower on the exposed grass than on the bank.
    def red(frame, x, y):
        return ImageStat.Stat(frame.crop((x - 8, y - 8, x + 8, y + 8))).mean[0]

    removed = red(pair, 750, 450) - red(single, 750, 450)
    foot = red(single, 1070, 520) - red(single, 1150, 520)
    print(f"Change after removal {removed:.1f}, snow at the foot above grass {foot:.1f}")
    if removed < 45:
        raise SystemExit("The old bank survived the block edit")
    if foot < 45 or red(single, 1070, 395) > 160:
        raise SystemExit("Expected a wider foot than crest on the remaining block")


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder

    def read(name):
        with Image.open(folder / f"{name}.png") as image:
            if image.size != (1728, 972):
                raise SystemExit(f"{name}.png must be 1728 by 972 pixels")
            return image.convert("RGB")

    check_field(read("top"), read("shift"))
    check_bank(read("pair"), read("single"))


if __name__ == "__main__":
    main()
