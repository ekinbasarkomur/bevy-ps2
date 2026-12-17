#!/usr/bin/env python3
"""Writes assets/tune.wav (a short original melody that loops) and assets/stereo.wav
(a file in a format the engine refuses, for the test).

    python3 examples/music/make-tune.py

The melody is made here from plain tones, so the example needs no recording from anywhere.
"""
import math, os, struct, wave

HERE = os.path.dirname(os.path.abspath(__file__))
RATE = 24000
# Steps of a pentatonic scale above 220 Hz, and how many eighth notes each lasts.
NOTES = [(0, 1), (2, 1), (4, 2), (7, 1), (4, 1), (2, 2), (0, 1), (4, 1), (9, 2), (7, 1), (4, 1), (2, 2), (0, 4)]
EIGHTH = 0.16


def tone(frequency, seconds, loudness):
    """A soft plucked note: the base tone and one overtone, fading out."""
    count = int(RATE * seconds)
    out = []
    for i in range(count):
        t = i / RATE
        fade = min(1.0, i / 200) * math.exp(-3.0 * t / seconds)
        wave_ = math.sin(2 * math.pi * frequency * t) + 0.3 * math.sin(4 * math.pi * frequency * t)
        out.append(wave_ * fade * loudness)
    return out


samples = []
for step, eighths in NOTES:
    samples += tone(220.0 * 2 ** (step / 12), EIGHTH * eighths, 0.45)
# A quiet bass note under each half of the phrase.
half = len(samples) // 2
for start, step in ((0, -12), (half, -5)):
    for i, value in enumerate(tone(220.0 * 2 ** (step / 12), half / RATE, 0.25)):
        samples[start + i] += value


def write(name, channels, values):
    with wave.open(os.path.join(HERE, "assets", name), "wb") as out:
        out.setnchannels(channels)
        out.setsampwidth(2)
        out.setframerate(RATE)
        out.writeframes(b"".join(struct.pack("<h", int(max(-1.0, min(1.0, v)) * 32000)) for v in values))


write("tune.wav", 1, samples)
write("stereo.wav", 2, samples[:2000])
print(f"tune.wav: {len(samples) / RATE:.2f} s, {len(samples) * 2 // 1024} KB")
