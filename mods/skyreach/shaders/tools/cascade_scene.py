#!/usr/bin/env python3
"""Print a seeded horizon-ctl script for a fresh, disposable waterfall test world."""
from argparse import ArgumentParser
from random import Random


def command(*words):
    print("command '" + " ".join(map(str, words)) + "'")


def fill(x, y, z, end_x, end_y, end_z, block):
    if y <= end_y:
        command("fill", x, y, z, end_x, end_y, end_z, block)


def ravine(seed, wide):
    rng = Random(seed)
    x = 26 if wide else 112
    command("tp", "@s", x, 148, 72, 180, 19)
    print("sleep 3")
    fill(x - 12, 137, 56, x + 12, 139, 84, "stone")
    fill(x - 12, 140, 56, x + 12, 141, 75, "andesite")
    fill(x - 12, 140, 76, x + 12, 140, 84, "stone")
    fill(x - 10, 140, 76, x + 10, 140, 82, "water")
    fill(x - 10, 142, 56, x + 10, 154, 59, "stone")

    # Keep the ledges at the same elevations for repeatable camera poses.
    # Change the bends, narrows, bank heights and exposed boulders.
    offset = 0
    heights = (153, 153, 152, 151, 151, 150, 148, 148, 147, 146, 146, 143, 142, 142, 141, 141)
    rock = ("stone", "andesite", "stone", "tuff")
    for z, floor in enumerate(heights, 60):
        if z >= 62:
            offset = max(-3, min(3, offset + rng.choice((-1, 0, 1))))
        width = rng.choice((2, 3, 4) if wide else (1, 1, 2))
        fill(x - 10, 142, z, x + 10, floor, z, rng.choice(rock))
        for side in (-1, 1):
            height = rng.randint(1, 3)
            edge = x + offset + side * (width + 1)
            left, right = sorted((edge, x + side * 10))
            fill(left, floor + 1, z, right, floor + height, z, rng.choice(rock))
            if height >= 2:
                top = floor + height + 1
                fill(left, top, z, right, top, z, "moss_block")
            if z >= 62 and rng.random() < 0.45:
                command("setblock", edge - side, floor + 1, z, "mossy_cobblestone")
        if wide and z in (64, 69):
            command("setblock", x + offset, floor + 1, z, "stone")

    # Only add the source. The game decides where the stream actually goes.
    radius = 1 if wide else 0
    fill(x - radius, 154, 60, x + radius, 154, 60, "water")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("seed", type=int)
    parser.add_argument("--wide", action="store_true", help="add a three-block source and two obstructions")
    args = parser.parse_args()
    ravine(args.seed, args.wide)
