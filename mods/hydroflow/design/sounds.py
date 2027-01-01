#!/usr/bin/env python3
"""Makes the sounds of the mod from noise and bubbles. Nothing is recorded or taken from anywhere.

    python3 mods/hydroflow/design/sounds.py
"""
import subprocess
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parent.parent / "mod/assets/hydroflow/sounds"
RATE = 44100
SECONDS = 9
COUNT = RATE * SECONDS


def noise(dice, shape, count=COUNT):
    """Noise with the loudness `shape(hertz)`. It is a sum of whole waves, so its end meets its beginning."""
    hertz = np.fft.rfftfreq(count, 1 / RATE)
    spectrum = shape(np.maximum(hertz, 1)) * np.exp(2j * np.pi * dice.random(hertz.size))
    spectrum[0] = 0
    wave = np.fft.irfft(spectrum, count)
    return wave / wave.std()


def swell(dice, slowest, fastest, depth):
    """Slow changes of loudness around 1."""
    return np.exp(depth * noise(dice, lambda f: ((f > slowest) & (f < fastest)) / np.sqrt(f)))


def bubbles(dice, many, low, high):
    """Bubbles that ring as they close: a sine that fades fast and rises a little. A bigger bubble sounds lower."""
    wave = np.zeros(COUNT)
    for _ in range(many):
        pitch = low * (high / low) ** dice.random()
        fade = pitch * 0.055 * (0.7 + 0.8 * dice.random())
        t = np.arange(int(min(0.25, 6 / fade) * RATE)) / RATE
        ring = np.sin(2 * np.pi * pitch * (t + 0.5 * 1.3 * t * t)) * np.exp(-fade * t) * np.minimum(t * 900, 1)
        at = dice.integers(COUNT)
        wave[(at + np.arange(t.size)) % COUNT] += ring * (low / pitch) ** 0.5 * dice.random() ** 2
    return wave


def band(low, high, slope):
    """Loud between two frequencies, and quieter by `slope` with each octave in between."""
    return lambda f: f**slope / (1 + (low / f) ** 4) / (1 + (f / high) ** 4)


def bright(dice):
    hiss = noise(dice, band(900, 7500, -0.45)) * swell(dice, 0.3, 9, 0.16)
    body = noise(dice, band(250, 1100, -0.3)) * swell(dice, 0.2, 5, 0.25)
    return 0.16 * hiss + 0.12 * body + 0.5 * bubbles(dice, 1500, 380, 2600)


def deep(dice):
    roar = noise(dice, band(70, 420, -0.55)) * swell(dice, 0.15, 3, 0.2)
    body = noise(dice, band(300, 1600, -0.6)) * swell(dice, 0.2, 6, 0.14)
    return 0.3 * roar + 0.13 * body + 0.4 * bubbles(dice, 500, 110, 420)


def surf(dice, seconds, force):
    """One wave on the shore: it topples, rushes up the sand and runs back hissing."""
    count = int(RATE * seconds)
    t = np.arange(count) / RATE
    rise = 0.28 - 0.14 * force
    fall = lambda start, up, down: np.where(t < start, 0, 1 - np.exp(-np.maximum(t - start, 0) / up)) * np.exp(-np.maximum(t - start, 0) / down)
    wave = 0.30 * noise(dice, band(500, 3800, -0.4), count) * fall(0, rise, 0.9)
    wave += 0.16 * noise(dice, band(1800, 8500, -0.3), count) * np.exp(-((t - 1.9) / 0.95) ** 2) * (1 + 0.3 * np.sin(23 * t + 3 * np.sin(5 * t)))
    wave += force * 0.75 * noise(dice, band(55, 380, -0.6), count) * fall(0.02, 0.05, 0.55)
    ring = np.zeros(count)
    for _ in range(int(500 + 500 * force)):
        pitch = 420 * 7 ** dice.random()
        fade = pitch * 0.06 * (0.7 + 0.8 * dice.random())
        at = int(RATE * min(0.1 + dice.exponential(1.1), seconds - 0.5))
        s = np.arange(min(int(6 / fade * RATE), count - at)) / RATE
        ring[at:at + s.size] += np.sin(2 * np.pi * pitch * (s + 0.6 * s * s)) * np.exp(-fade * s) * np.minimum(s * 900, 1) * dice.random() ** 2 * np.exp(-at / RATE)
    wave += 0.22 * ring
    return wave * np.minimum(1, (seconds - t) / 0.8) * np.minimum(1, t / 0.02)


def write(name, wave):
    wave = np.tanh(wave / np.abs(wave).max() * 1.6) * 0.8
    path = OUT / f"{name}.ogg"
    path.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libvorbis",
                    "-q:a", "3", "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", str(path)],
                   input=wave.astype("<f4").tobytes(), check=True)
    print(path.name, path.stat().st_size // 1024, "KB")


for i, make in enumerate([bright, deep]):
    write(f"waterfall/{make.__name__}", make(np.random.default_rng(40 + i)))
for i in range(3):
    write(f"surf/wash_{i + 1}", surf(np.random.default_rng(50 + i), 4.5, 0.12) * 0.8)
    write(f"surf/crash_{i + 1}", surf(np.random.default_rng(60 + i), 5, 1))
