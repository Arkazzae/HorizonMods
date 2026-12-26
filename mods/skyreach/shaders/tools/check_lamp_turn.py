#!/usr/bin/env python3
"""Track the same wall patches while other lamps enter and leave the view."""
import argparse
import json
import math
import subprocess
import time
from itertools import pairwise
from pathlib import Path

from PIL import Image, ImageStat


def capture(socket, scene, angles):
    def ctl(*args):
        reply = subprocess.check_output(["horizon-ctl", "--socket", str(socket), *map(str, args)], timeout=30)
        status = json.loads(reply)
        if "error" in status:
            raise RuntimeError(status["error"])
        return status

    def pose(yaw):
        x, z = (0.5, 0.5) if scene == "row" else (2, 3)
        ctl("camera", "pose", x, 173, z, yaw, 4, "--fov", 70)

    pose(angles[0])
    time.sleep(2)
    result = ctl("export", "start", scene, "--size", "640x360", "--fps", 30,
                 "--frames", len(angles), "--hold")
    try:
        for index, yaw in enumerate(angles):
            pose(yaw)
            ctl("export", "step", 1)
            deadline = time.monotonic() + 30
            while True:
                status = ctl("export", "status")
                if not status["active"]:
                    if index + 1 == len(angles):
                        return Path(result["path"])
                    raise RuntimeError("Export stopped early")
                if status["held"] and status["frames_submitted"] == index + 1:
                    break
                if time.monotonic() > deadline:
                    raise TimeoutError("Export stalled")
                time.sleep(0.01)
    finally:
        if ctl("export", "status")["active"]:
            ctl("export", "stop")
    return Path(result["path"])


def sample(path, yaw, bearings):
    with Image.open(path) as image:
        if image.size != (640, 360):
            raise SystemExit("Expected a 640x360 capture")
        # Project each bearing just above the lamps, clear of the flames.
        focal = 180 / math.tan(math.radians(35))
        channels = []
        for bearing in bearings:
            x = round(320 + focal * math.tan(math.radians(bearing - yaw)))
            patch = image.crop((x - 10, 134, x + 10, 165)).convert("RGB")
            channels.extend(ImageStat.Stat(patch).mean)
        return channels


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scene", choices=["row", "pair"])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--socket", type=Path, help="capture the room with horizon-ctl")
    source.add_argument("--export", type=Path, help="recheck the same export")
    args = parser.parse_args()
    if args.scene == "row":
        sweep = [-99 + i / 4 for i in range(73)]
        angle = math.degrees(math.atan2(6, 33.5))
        bearings = [-90 - angle, -90 + angle]
        start, hold, end = 50, 45, 40
    else:
        sweep = list(range(-44, 45))
        bearings = [0]
        start, hold, end = 51, 36, 36
    angles = ([sweep[0]] * start + sweep
              + [sweep[-1]] * hold + sweep[::-1] + [sweep[0]] * end)
    folder = args.export or capture(args.socket, args.scene, angles)
    frames = sorted(folder.glob("frame_*.png"))
    if len(frames) != len(angles):
        raise SystemExit(f"Expected {len(angles)} frames in {folder}")
    samples = [sample(frame, yaw, bearings) for frame, yaw in zip(frames, angles)]
    peak, i = max((max(abs(x - y) for x, y in zip(a, b)), i)
                  for i, (a, b) in enumerate(pairwise(samples), 1) if i > 40)
    print(f"{folder} peak channel change {peak:.2f}/255 at {frames[i].name}")
    if peak > 8:
        raise SystemExit("Light jumped during a camera turn")
    if args.scene == "row" and any(b - r < 15 or rr - bb < 15 for r, _, b, rr, _, bb in samples[40:]):
        raise SystemExit("Expected blue and warm light on the far wall")
    if args.scene == "pair" and max(row[0] for row in samples) < 80:
        raise SystemExit("The pair did not light the wall")


if __name__ == "__main__":
    main()
