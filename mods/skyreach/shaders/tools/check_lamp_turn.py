#!/usr/bin/env python3
"""Check lamp stability during a turn and colour blending between lanterns."""
import argparse
import json
import math
import subprocess
import time
from itertools import pairwise
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter, ImageStat


def capture(socket, scene, poses):
    def ctl(*args):
        reply = subprocess.check_output(["horizon-ctl", "--socket", str(socket), *map(str, args)], timeout=30)
        status = json.loads(reply)
        if "error" in status:
            raise RuntimeError(status["error"])
        return status

    def pose(view):
        ctl("camera", "pose", *view, "--fov", 70)

    pose(poses[0])
    time.sleep(2)
    result = ctl("export", "start", scene, "--size", "640x360", "--fps", 30,
                 "--frames", len(poses), "--hold")
    try:
        for index, view in enumerate(poses):
            pose(view)
            ctl("export", "step", 1)
            deadline = time.monotonic() + 30
            while True:
                status = ctl("export", "status")
                if not status["active"]:
                    if index + 1 != len(poses):
                        raise RuntimeError("Export stopped early")
                    break
                if status["held"] and status["frames_submitted"] == index + 1 < len(poses):
                    break
                if time.monotonic() > deadline:
                    raise TimeoutError("Export stalled")
                time.sleep(0.01)
    finally:
        if ctl("export", "status")["active"]:
            ctl("export", "stop")
    # The encoder may still be writing PNGs after the last frame was submitted.
    folder = Path(result["path"])
    manifest = folder / "export.json"
    deadline = time.monotonic() + 30
    while not manifest.exists():
        if time.monotonic() > deadline:
            raise TimeoutError(f"Export did not finish in {folder}")
        time.sleep(0.05)
    export = json.loads(manifest.read_text())
    if export["state"] != "finished" or export["frames_written"] != len(poses):
        raise RuntimeError(f"Incomplete frame sequence in {folder}")
    return folder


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


def check_return(scene, frames, angles):
    # Compare identical views just as the right lamp enters the frame.
    # Gradual changes during the turn can pass a frame-to-frame check.
    if scene == "row":
        yaw, patches = -88.5, [(510, 52), (580, 124), (545, 196)]
    else:
        yaw, patches = -37, [(588, 48), (600, 140), (590, 204)]

    def sample_room(frame):
        with Image.open(frame) as image:
            values = []
            for x, y in patches:
                patch = image.crop((x, y, x + 20, y + 20)).convert("RGB")
                values.extend(ImageStat.Stat(patch).mean)
            return values

    first, second = [sample_room(frame) for frame, angle in zip(frames, angles) if angle == yaw]
    shift = max(abs(a - b) for a, b in zip(first, second))
    print(f"Right lamp, same view on return: {shift:.2f}/255")
    if shift > 10:
        raise SystemExit("The right lamp changed the room after entering the view")


def check_ceiling(frame):
    # Follow the diagonal between the middle and right lanterns. A fixed
    # crease looks identical on both passes, so check its neighbours too.
    with Image.open(frame) as image:
        grey = image.convert("L")

    def light(x, y):
        return ImageStat.Stat(grey.crop((x - 5, y - 3, x + 5, y + 3))).mean[0]

    points = [(482, 59), (472, 64), (462, 69)]
    middle = sum(light(x, y) for x, y in points) / len(points)
    sides = sum(light(x - 36, y) + light(x + 36, y) for x, y in points) / (2 * len(points))
    print(f"Right ceiling, dip between lamps: {sides - middle:.2f}/255")
    if middle < 45 or sides - middle > 5:
        raise SystemExit("Dark seam between lanterns on the right ceiling")


def check_blend(frame):
    # Horizontal profiles across the warm/cool transition, clear of the
    # lanterns, the rear corner and the seam between wall and ceiling.
    with Image.open(frame) as image:
        for surface, y in (("ceiling", 44), ("wall", 160)):
            strip = image.crop((260, y - 5, 416, y + 5)).convert("RGB")
            line = strip.resize((strip.width, 1), Image.Resampling.BOX)
            red, _, blue = line.split()
            warmth = [r - b for r, b in zip(red.tobytes(), blue.tobytes())]
            step = max(abs(a - b) for a, b in zip(warmth, warmth[10:]))
            print(f"Warm/cool transition on {surface}, largest R-B step over 10 px: {step}")
            if max(warmth) - min(warmth) < 12:
                raise SystemExit(f"Lost the colour difference between lamps on the {surface}")
            if step > 16:
                raise SystemExit(f"Hard colour boundary on the {surface}")


def wall_pixel(yaw, y, z):
    # Project (-4, y, z) on the right wall, viewed from (2, 173, 3).
    down, forward = 173 - y, z - 3
    angle = math.radians(yaw)
    pitch = math.radians(4)
    focal = 180 / math.tan(math.radians(35))
    side = 6 * math.cos(angle) - forward * math.sin(angle)
    ahead = 6 * math.sin(angle) + forward * math.cos(angle)
    depth = ahead * math.cos(pitch) + down * math.sin(pitch)
    x = round(320 + focal * side / depth)
    row = round(180 + focal * (down * math.cos(pitch) - ahead * math.sin(pitch)) / depth)
    return x, row


def check_wall_return(frames, angles):
    # Follow the wall behind the near torches from its first full
    # appearance. At 44 degrees the camera holds still for a second.
    outward = {}
    peak = 0.0
    for frame, yaw in zip(frames, angles):
        if not 14 <= yaw < 44:
            continue
        x, y = wall_pixel(yaw, 172.5, 6)
        with Image.open(frame) as image:
            patch = image.crop((x - 10, y - 10, x + 10, y + 10)).convert("RGB")
            rgb = ImageStat.Stat(patch).mean
        if yaw in outward:
            peak = max(peak, *(abs(a - b) for a, b in zip(rgb, outward[yaw])))
        else:
            outward[yaw] = rgb
    print(f"Wall near redstone torches, largest change on return: {peak:.2f}/255")
    if peak > 8:
        raise SystemExit("Wall changed colour as redstone torches entered the view")


def wall_sample(frame, yaw):
    x, y = wall_pixel(yaw, 171.7, 8.2)
    with Image.open(frame) as image:
        red = image.crop((x - 13, y - 8, x + 13, y + 8)).getchannel("R")
        smooth = red.filter(ImageFilter.GaussianBlur(1))
        return ImageStat.Stat(ImageChops.difference(red, smooth)).rms[0]


TORCH_COUNT = {"pair": 0, "three": 1, "four": 2, "six": 4}


def check_torches(frame, scene):
    # At the end of the turn each torch has a red tip against the wall.
    # An export of just the lanterns would pass the noise check too.
    tips = [(425, 265, 5), (451, 248, 5), (208, 202, 2), (234, 199, 2)]
    with Image.open(frame) as image:
        for index, (x, y, r) in enumerate(tips):
            tip = image.crop((x - r, y - r, x + r, y + r)).convert("RGB")
            red, green, _ = ImageStat.Stat(tip).mean
            if (red - green > 40) != (index < TORCH_COUNT[scene]):
                raise SystemExit(f"Wrong redstone torch layout for scene {scene}")


def check_overlap(frames, angles):
    # The soul lantern casts a shadow in the red channel of the warm
    # light. Skipping that shadow entirely also gives a low noise score.
    for frame, yaw in zip(frames, angles):
        if yaw != 0:
            continue
        with Image.open(frame) as image:
            def level(y):
                return ImageStat.Stat(image.crop((428, y - 2, 448, y + 2))).mean[0]

            dip = (level(244) + level(264)) / 2 - level(254)
            print(f"Lantern shadow on floor, red drop {dip:.2f}/255")
            if not 12 < dip < 36:
                raise SystemExit("Check the shadow behind the soul lantern with ray tracing on")

    noise = [wall_sample(frame, yaw) for frame, yaw in zip(frames, angles) if 0 <= yaw <= 34]
    average = sum(noise) / len(noise)
    print(f"Right wall red noise, mean {average:.2f}, peak {max(noise):.2f}")
    if average > 1.35 or max(noise) > 2.5:
        raise SystemExit("Coloured speckles on the wall behind the soul lantern")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scene", choices=["row", *TORCH_COUNT])
    parser.add_argument("--rt", action="store_true", help="check the traced shadow behind the soul lantern")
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
    x, z = (0.5, 0.5) if args.scene == "row" else (2, 3)
    poses = [(x, 173, z, yaw, 4) for yaw in angles]
    folder = args.export or capture(args.socket, args.scene, poses)
    frames = sorted(folder.glob("frame_*.png"))
    if len(frames) != len(angles):
        raise SystemExit(f"Expected {len(angles)} frames in {folder}")
    samples = [sample(frame, yaw, bearings) for frame, yaw in zip(frames, angles)]
    peak, i = max((max(abs(x - y) for x, y in zip(a, b)), i)
                  for i, (a, b) in enumerate(pairwise(samples), 1) if i > 40)
    print(f"{folder} peak channel change {peak:.2f}/255 at {frames[i].name}")
    check_return(args.scene, frames, angles)
    if args.scene != "row":
        check_torches(frames[angles.index(sweep[-1])], args.scene)
        check_blend(frames[angles.index(0)])
        check_wall_return(frames, angles)
        if args.rt:
            check_overlap(frames, angles)
    else:
        for frame, yaw in zip(frames, angles):
            if yaw == -90:
                check_ceiling(frame)
    if peak > 8:
        raise SystemExit("Light jumped during a camera turn")
    if args.scene == "row" and any(b - r < 15 or rr - bb < 15 for r, _, b, rr, _, bb in samples[40:]):
        raise SystemExit("Expected blue and warm light on the far wall")
    if args.scene != "row" and max(row[0] for row in samples) < 80:
        raise SystemExit("The lanterns did not light the wall")


if __name__ == "__main__":
    main()
