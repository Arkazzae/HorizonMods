"""Makes the looping sounds of the weather out of filtered noise. Needs numpy and ffmpeg. The result is committed."""
import subprocess
from pathlib import Path

import numpy as np

RATE = 44100
OUT = Path(__file__).resolve().parents[1] / 'mod/assets/weatherfront/sounds/weather'


def noise(rng, n, shape):
    """Noise with the given spectrum. It is periodic, so the loop has no seam."""
    spectrum = np.fft.rfft(rng.standard_normal(n))
    f = np.fft.rfftfreq(n, 1 / RATE)
    return np.fft.irfft(spectrum * shape(np.maximum(f, 1.0)), n)


def unit(x):
    return x / np.sqrt(np.mean(x * x))


def band(low, high, steep=2):
    return lambda f: 1 / (1 + (low / f) ** (2 * steep)) / (1 + (f / high) ** (2 * steep))


def gusts(rng, n, seconds, low, high):
    """Slow swells of strength, periodic like the noise."""
    slow = noise(rng, n, lambda f: 0.0 * f)
    t = np.arange(n) / n * 2 * np.pi
    for k in range(1, int(n / RATE / seconds) + 1):
        slow += rng.standard_normal() * np.cos(k * t + rng.uniform(0, 2 * np.pi))
    slow = (slow - slow.min()) / np.ptp(slow)
    return low + (high - low) * slow


def howl(rng, n, pitch, width, sway):
    """A tone of the wind: narrow noise whose strength comes and goes."""
    tone = sum(unit(noise(rng, n, band(pitch * k - width, pitch * k + width, 4))) / k for k in (1, 2))
    return tone * gusts(rng, n, sway, 0, 1) ** 2


def sand(rng, n):
    roar = unit(noise(rng, n, lambda f: band(60, 700)(f) * f ** -0.35))
    hiss = unit(noise(rng, n, band(2600, 9000))) * gusts(rng, n, 0.7, 0.3, 1)
    return (roar * 1.0 + hiss * 0.34) * gusts(rng, n, 2.2, 0.55, 1) + 0.35 * howl(rng, n, 310, 24, 2.0)


def downpour(rng, n):
    sheet = unit(noise(rng, n, lambda f: band(350, 7500)(f) * f ** -0.25))
    low = unit(noise(rng, n, band(70, 260)))
    drops = np.zeros(n)
    # Single heavy drops on leaves stand out of the roar.
    for at in rng.integers(0, n, int(n / RATE * 210)):
        size = rng.uniform(0.2, 1) ** 2
        length = int(RATE * 0.012)
        t = np.arange(length) / RATE
        drop = np.sin(2 * np.pi * rng.uniform(700, 2600) * t) * np.exp(-t * 420) * size
        drops[(at + np.arange(length)) % n] += drop
    return (sheet + 0.5 * low) * gusts(rng, n, 2.5, 0.8, 1) + 0.55 * unit(drops)


def gale(rng, n):
    roar = unit(noise(rng, n, lambda f: band(45, 480)(f) * f ** -0.4))
    return roar * gusts(rng, n, 1.5, 0.5, 1) + 0.5 * howl(rng, n, 220, 15, 1.7) + 0.42 * howl(rng, n, 395, 20, 1.3)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for seed, (name, make, seconds) in enumerate([('sand', sand, 11), ('downpour', downpour, 9), ('gale', gale, 13)]):
        rng = np.random.default_rng(seed + 40)
        sides = []
        for _ in range(2):
            x = unit(make(rng, seconds * RATE))
            sides.append(np.tanh(x * 0.24) * 0.9)
        raw = (np.stack(sides, 1) * 32767).astype('<i2').tobytes()
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 's16le', '-ar', str(RATE), '-ac', '2', '-i', '-',
                        '-map_metadata', '-1', '-fflags', '+bitexact', '-flags:a', '+bitexact',
                        '-c:a', 'libvorbis', '-q:a', '3', str(OUT / f'{name}.ogg')], input=raw, check=True)


main()
