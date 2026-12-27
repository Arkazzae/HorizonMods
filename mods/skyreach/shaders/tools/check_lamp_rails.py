#!/usr/bin/env python3
"""Check the pool of light below a partition of narrow rails."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import ImageChops, ImageStat

from check_lamps import patch


def check(folder, rt):
    def floor(name):
        return patch(folder / f"{name}.png", (300, 160, 1428, 780))

    def level(name):
        return ImageStat.Stat(floor(name)).mean[0]

    dark, bright = level("stone"), level("air")
    closed = floor("closed")
    if bright - dark < 90 or abs(level("solid") - dark) > 5:
        raise SystemExit("Check the open room and the solid trapdoors")
    if not dark + 20 < level("cutout") < level("closed") < level("opened") - 4:
        raise SystemExit("Check the relative brightness through the cutouts and gates")
    for name in ("still0", "still1", "still2", "shut"):
        change = ImageStat.Stat(ImageChops.difference(closed, floor(name))).mean[0]
        print(f"{name} mean change {change:.2f}/255")
        if change > 3:
            raise SystemExit(f"Unstable shadow in {name}")

    def row(name):
        # The lantern is four blocks ahead of this row. Halfway along
        # the beam, odd columns cross the join between adjacent rails.
        strip = patch(folder / f"{name}.png", (300, 210, 1428, 258)).resize((1128, 48))

        def sample(column):
            x = round(564 + column * 126.2)
            return ImageStat.Stat(strip.crop((x - 24, 0, x + 24, 48))).mean[0]

        return [(sample(-i) + sample(i)) / 2 for i in range(5)]

    air = row("air")
    for name in ("bars", "fence", "closed", "opened"):
        loss = [a - b for a, b in zip(air, row(name))]
        print(f"{name} attenuation", *[round(v, 1) for v in loss])
        if min(loss) < 2 or max(loss) > 60:
            raise SystemExit(f"Check the shadow cast by {name}")
        # Traced shadows resolve individual posts. The grid models their
        # average area, so it should never draw a stripe at a cell edge.
        if not rt:
            for i in (1, 3):
                if abs(loss[i] - (loss[i - 1] + loss[i + 1]) / 2) > 2:
                    raise SystemExit(f"Extra shadow between adjacent rails in {name}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--rt", action="store_true", help="expect shadows of individual posts")
    args = parser.parse_args()
    check(args.folder, args.rt)
