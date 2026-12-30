#!/usr/bin/env python3
"""Draws the textures of the shader pack. Nothing is read from disk, so the same seed gives the same files.

noise.png  256x256, tiles in both directions, four independent channels:
           R soft clouds, G finer clouds, B ridges (curtains, veins), A white noise per texel
sheet.png  512x512, periodic wave surface for fast currents:
           RG signed slopes, B height, A convergence of the slopes
basalt.png 512x512, periodic cooling crust on lava:
           RG signed slopes, B exposed fissures, A plate age and grain
cloud.png  64x64x64, tiles in all three directions, the slices one below another:
           R billows of a cloud, G small billows that eat into its edge, B wisps
cloud_map.png  512x512, tiles in both directions, the sky seen from below:
           R where heaps of cloud stand and how high they grow, G feathers of ice, B ripples of small clouds high up,
           A how tall the heaps of a region are

Usage: make_textures.py [output folder]      Needs numpy and Pillow.
"""
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image

OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent / "pack"


def gradient_noise(size, cells, rng):
    """Perlin's 1985 gradient noise with the quintic fade of 2002, on a lattice that wraps."""
    angle = rng.random((cells, cells)) * 2 * math.pi
    gx, gy = np.cos(angle), np.sin(angle)
    p = np.arange(size) * cells / size
    x, y = np.meshgrid(p, p)
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - x0, y - y0

    def corner(ox, oy):
        ix, iy = (x0 + ox) % cells, (y0 + oy) % cells
        return gx[iy, ix] * (fx - ox) + gy[iy, ix] * (fy - oy)

    fade = lambda t: t * t * t * (t * (t * 6 - 15) + 10)
    u, v = fade(fx), fade(fy)
    top = corner(0, 0) * (1 - u) + corner(1, 0) * u
    bottom = corner(0, 1) * (1 - u) + corner(1, 1) * u
    return top * (1 - v) + bottom * v


def octaves(size, cells, count, rng, shape=lambda n: n):
    total = sum(shape(gradient_noise(size, cells << i, rng)) * 0.5**i for i in range(count))
    ranks = total.ravel().argsort().argsort().reshape(total.shape)
    # Every value is equally common, so a threshold in the shader means "this share of the area".
    return ranks / (total.size - 1)


def noise(size=256):
    rng = np.random.default_rng(2412)
    channels = [
        octaves(size, 4, 5, rng),
        octaves(size, 8, 4, rng),
        octaves(size, 4, 4, rng, lambda n: 0.35 - abs(n)),
        rng.random((size, size)),
    ]
    return Image.fromarray((np.stack(channels, -1) * 255 + 0.5).astype(np.uint8), "RGBA")


def sheet(size=512):
    """A periodic patch of short waves. All four channels describe the same moving folds."""
    rng = np.random.default_rng(8731)
    k = np.fft.fftfreq(size) * size
    x, y = np.meshgrid(k, k)
    radius = np.hypot(x, y)
    # Most energy is in the large rolls. Cut off the smallest waves well
    # before Nyquist so the specular lobe stays continuous under motion.
    spectrum = np.fft.fft2(rng.standard_normal((size, size)))
    amplitude = np.exp(-(radius / 35)**2 - (5 / np.maximum(radius, 0.1))**2) / (1 + radius**2)
    surface = np.fft.ifft2(spectrum * amplitude).real
    surface /= surface.std()
    # Sharpen the crests and broaden the troughs before differentiating.
    height = surface + 0.23 * (surface**2 - 1)

    def slope(a, axis):
        return (np.roll(a, -1, axis) - np.roll(a, 1, axis)) * 0.5

    dx, dy = slope(height, 1), slope(height, 0)
    convergence = -(slope(dx, 1) + slope(dy, 0))
    spread = 0.5 * (dx.std() + dy.std())
    field = np.stack((dx / spread, dy / spread, surface, convergence / convergence.std()), -1)
    return Image.fromarray(np.uint8(np.clip(128 + 36 * field, 0, 255) + 0.5))


def gradient_noise_3d(size, cells, rng):
    """The same in three dimensions."""
    g = rng.normal(size=(cells, cells, cells, 3))
    g /= np.linalg.norm(g, axis=-1, keepdims=True)
    p = np.arange(size) * cells / size
    z, y, x = np.meshgrid(p, p, p, indexing="ij")
    at = np.stack([x, y, z], -1)
    low = np.floor(at).astype(int)
    f = at - low
    w = f * f * f * (f * (f * 6 - 15) + 10)
    total = np.zeros((size,) * 3)
    for corner in np.ndindex(2, 2, 2):
        o = np.array(corner)
        i = (low + o) % cells
        share = np.prod(np.where(o == 1, w, 1 - w), axis=-1)
        total += share * np.sum(g[i[..., 2], i[..., 1], i[..., 0]] * (f - o), axis=-1)
    return total


def cells_3d(size, cells, rng):
    """Worley's cellular noise (1996). One minus the square of the distance to the nearest point: balls side by side."""
    points = rng.random((cells, cells, cells, 3))
    p = (np.arange(size) + 0.5) * cells / size
    z, y, x = np.meshgrid(p, p, p, indexing="ij")
    at = np.stack([x, y, z], -1)
    low = np.floor(at).astype(int)
    nearest = np.full((size,) * 3, 9.0)
    for shift in np.ndindex(3, 3, 3):
        cell = low + np.array(shift) - 1
        i = cell % cells
        away = cell + points[i[..., 2], i[..., 1], i[..., 0]] - at
        nearest = np.minimum(nearest, np.sum(away * away, -1))
    return 1 - np.clip(nearest, 0, 1)


def even(a):
    """Stretched to 0-1, without the rare extremes."""
    low, high = np.percentile(a, 0.5), np.percentile(a, 99.5)
    return np.clip((a - low) / (high - low), 0, 1)


def cloud(size=64):
    """Cellular noise in three sizes makes the billows, Perlin noise makes them uneven (after Schneider and Vos, 2015)."""
    rng = np.random.default_rng(1224)
    soft = even(sum(gradient_noise_3d(size, 3 << i, rng) * 0.5**i for i in range(3)))
    billows = even(even(sum(cells_3d(size, c, rng) * w for c, w in ((4, 0.58), (8, 0.28), (16, 0.14)))) * 0.72 + soft * 0.28)
    small = even(sum(cells_3d(size, c, rng) * w for c, w in ((5, 0.55), (10, 0.3), (20, 0.15))))
    wisps = 1 - even(sum(np.abs(gradient_noise_3d(size, 4 << i, rng)) * 0.5**i for i in range(3)))
    volume = np.stack([billows, small, wisps], -1)
    return Image.fromarray((volume.reshape(size * size, size, 3) * 255 + 0.5).astype(np.uint8), "RGB")


def heaps(size=512, count=95):
    """Heaps of cloud of many sizes: each a few round mounds that grow together. Higher values are deeper inside."""
    rng = np.random.default_rng(57)
    p = (np.arange(size) + 0.5) / size
    x, y = np.meshgrid(p, p)
    total = np.zeros((size, size))
    for _ in range(count):
        cx, cy = rng.random(2)
        radius = 0.020 + 0.055 * rng.random() ** 1.8
        turn = rng.random() * math.pi
        for _ in range(rng.integers(3, 8)):
            along, across = rng.normal(0, 0.95) * radius, rng.normal(0, 0.45) * radius
            mx, my = cx + along * math.cos(turn) - across * math.sin(turn), cy + along * math.sin(turn) + across * math.cos(turn)
            r = radius * rng.uniform(0.55, 1.0)
            dx, dy = (x - mx + 0.5) % 1 - 0.5, (y - my + 0.5) % 1 - 0.5
            total += np.exp(5.0 * (r / 0.075) ** 0.5 * np.exp(-(dx * dx + dy * dy) / (r * r) * 1.1)) - 1
    total = np.log1p(total)
    # Some regions are full of them, some empty, and between them the values still fall evenly.
    regions = gradient_noise(size, 3, rng) + 0.5 * gradient_noise(size, 6, rng)
    total += regions * 1.7 + gradient_noise(size, 24, rng) * 0.25
    ranks = total.ravel().argsort().argsort().reshape(total.shape)
    return ranks / (total.size - 1)


def feathers(size=512):
    """Tufts of ice crystals that the wind combs into long curved hair: a picture smeared along a flow without sources."""
    rng = np.random.default_rng(88)
    stream = gradient_noise(size, 2, rng) * 42 + gradient_noise(size, 5, rng) * 7 + gradient_noise(size, 13, rng) * 2
    vx = 1.0 + (np.roll(stream, -1, 0) - np.roll(stream, 1, 0)) * 0.5
    vy = -(np.roll(stream, -1, 1) - np.roll(stream, 1, 1)) * 0.5
    speed = np.hypot(vx, vy) + 1e-6
    vx, vy = vx / speed, vy / speed

    def read(image, px, py):
        x0, y0 = np.floor(px).astype(int), np.floor(py).astype(int)
        fx, fy = px - x0, py - y0
        a, b = image[y0 % size, x0 % size], image[y0 % size, (x0 + 1) % size]
        c, d = image[(y0 + 1) % size, x0 % size], image[(y0 + 1) % size, (x0 + 1) % size]
        return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy

    total = np.zeros((size, size))
    # Broad veils with some fine hair in them, thick and thin, long and short.
    for cells, steps, share, bare in ((8, 90, 0.8, 0.45), (20, 130, 1.0, 0.50), (45, 150, 0.8, 0.52), (100, 170, 0.45, 0.55)):
        where_ = np.clip(even(gradient_noise(size, 4, rng) + 0.8 * gradient_noise(size, 9, rng)) - 0.42, 0, 1)
        px, py = np.meshgrid(np.arange(size, dtype=float), np.arange(size, dtype=float))
        # Every hair starts somewhere else. Starting together along the rim of a patch they would look like a comb.
        tufts = np.clip(even(gradient_noise(size, cells, rng)) - bare, 0, 1) * read(where_, px + gradient_noise(size, max(cells, 20), rng) * 150, py)
        smeared = np.zeros((size, size))
        for i in range(steps):
            smeared += read(tufts, px, py) * min((i + 1) / (steps * 0.4), 1) * (1 - i / steps) ** 1.3
            dx, dy = read(vx, px, py), read(vy, px, py)
            px, py = px - dx, py - dy
        total += even(smeared) * share
    return even(total) ** 0.75


def ripples(size=512, cells=30):
    """Flocks of tiny clouds, as on a mackerel sky: soft puffs of uneven size in rows, in patches."""
    rng = np.random.default_rng(19)
    p = np.arange(size) * cells / size
    x, y = np.meshgrid(p, p)
    x = x + gradient_noise(size, 6, rng) * 1.5 + gradient_noise(size, 40, rng) * 0.5
    y = y + gradient_noise(size, 6, rng) * 1.5 + gradient_noise(size, 40, rng) * 0.5
    points = rng.random((cells, cells, 2)) * 0.6 + 0.2
    big = np.clip(rng.random((cells, cells)) * 1.5 - 0.25, 0, 1)
    low_x, low_y = np.floor(x).astype(int), np.floor(y).astype(int)
    puffs = np.zeros((size, size))
    for ox, oy in np.ndindex(5, 5):
        i, j = low_x + ox - 2, low_y + oy - 2
        away, much = points[j % cells, i % cells], big[j % cells, i % cells]
        puffs += much * np.exp(-((i + away[..., 0] - x) ** 2 * 4.5 + (j + away[..., 1] - y) ** 2 * 8.0))
    patches = np.clip(even(gradient_noise(size, 4, rng) + 0.5 * gradient_noise(size, 8, rng)) - 0.45, 0, 1) / 0.55
    return np.clip(puffs * patches * 1.5, 0, 1)


def cloud_map(size=512):
    rng = np.random.default_rng(6)
    tall = even(gradient_noise(size, 5, rng) + 0.6 * gradient_noise(size, 12, rng))
    return Image.fromarray((np.stack([heaps(size), feathers(size), ripples(size), tall], -1) * 255 + 0.5).astype(np.uint8), "RGBA")


def basalt(size=512):
    """Tile a broken skin. Distort both fracture scales with the same flow."""
    rng = np.random.default_rng(42)
    y, x = np.indices((size, size)) / size

    def field(n, layers):
        a = sum(gradient_noise(size, n << k, rng) * 0.53**k for k in range(layers))
        return a / a.std()

    def fractures(cells):
        # The two nearest seeds meet along a cooling joint. Keep a
        # separate age for each plate so its interior cools as a unit.
        u, v = x * cells, y * cells
        i, j = np.floor(u).astype(int), np.floor(v).astype(int)
        points = rng.uniform(0.06, 0.94, (cells, cells, 3))
        first = second = np.full_like(u, np.inf)
        age = np.zeros_like(u)
        for a, b in np.ndindex(5, 5):
            ix, iy = i + a - 2, j + b - 2
            seed = points[iy % cells, ix % cells]
            d = (ix + seed[..., 0] - u)**2 + (iy + seed[..., 1] - v)**2
            age = np.where(d < first, seed[..., 2], age)
            second = np.minimum(second, np.maximum(first, d))
            first = np.minimum(first, d)
        return np.sqrt(second) - np.sqrt(first), age

    x += 0.017 * field(4, 4) + 0.0016 * field(29, 3)
    y += 0.017 * field(4, 4) + 0.0016 * field(29, 3)
    edge, age = fractures(9)
    branch, _ = fractures(26)
    grain = field(58, 3)
    fissure = np.exp(-edge * (15.0 + 9.0 * age))
    hairline = np.exp(-branch * 19.0) * np.clip(0.49 + 0.41 * field(7, 4), 0.0, 1.0)
    folds = field(12, 4)
    height = 0.36 * folds - fissure - 0.57 * hairline + 0.22 * age + 0.065 * grain
    heat = 0.89 * fissure + 0.51 * hairline + 0.12 * np.exp(-edge * 5.0)
    cool = 0.23 + 0.52 * age + 0.11 * folds + 0.071 * grain
    dx = np.roll(height, -1, 1) - np.roll(height, 1, 1)
    dy = np.roll(height, -1, 0) - np.roll(height, 1, 0)
    out = np.stack((0.5 + 0.53 * dx, 0.5 + 0.53 * dy, heat, cool), -1)
    return Image.fromarray(np.uint8(np.clip(out, 0, 1) * 255 + 0.5))


if __name__ == "__main__":
    for name, make in (("noise", noise), ("sheet", sheet), ("basalt", basalt), ("cloud", cloud), ("cloud_map", cloud_map)):
        image = make()
        path = OUT / (name + ".png")
        image.save(path, optimize=True)
        print(path.name, image.size, path.stat().st_size, "bytes")
