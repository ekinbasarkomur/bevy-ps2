#!/usr/bin/env python3
"""Writes assets/day.wav and assets/night.wav: two short original tunes that loop, in the
one format the engine plays from a file (16-bit mono, 24,000 samples a second).

    python3 examples/echoes/make-tunes.py

Both are plain sine notes at one steady loudness each (day 12,000, night 6,000 of
32,767), so that the example's checks can tell from the level of the mix which of the
two is playing, and how far a fade has come.
"""
import math, os, struct, wave

HERE = os.path.dirname(os.path.abspath(__file__))
RATE = 24000
NOTE = 0.25                                 # seconds a note lasts
EDGE = 0.005                                # seconds a note takes to come and go
# Semitones above 220 Hz, one per note; two seconds each.
TUNES = {
    "day": (12000, [12, 16, 19, 16, 14, 17, 21, 17]),
    "night": (6000, [0, 3, 7, 3, -2, 2, 5, 2]),
}

for name, (loudness, notes) in TUNES.items():
    samples = []
    for semitones in notes:
        frequency = 220 * 2 ** (semitones / 12)
        count = int(RATE * NOTE)
        for i in range(count):
            edge = min(1.0, i / (RATE * EDGE), (count - 1 - i) / (RATE * EDGE))
            samples.append(int(math.sin(2 * math.pi * frequency * i / RATE) * edge * loudness))
    with wave.open(os.path.join(HERE, "assets", f"{name}.wav"), "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(RATE)
        out.writeframes(b"".join(struct.pack("<h", v) for v in samples))
    print(f"{name}.wav: {len(samples) / RATE:.1f} s, {len(samples) * 2 // 1024} KB")
