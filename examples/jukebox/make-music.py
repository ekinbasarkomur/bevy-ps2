#!/usr/bin/env python3
"""Writes assets/drift.wav: eight seconds of slow original music that loops, in the one
format the engine plays from a file (16-bit mono, 24,000 samples a second).

    python3 examples/jukebox/make-music.py

Everything is worked out here from sine waves, so the example needs no recording from
anywhere: four chords, each played as a soft rising arpeggio over a held low note.
"""
import math, os, struct, wave

HERE = os.path.dirname(os.path.abspath(__file__))
RATE = 24000
BAR = 2.0                                   # seconds a chord lasts
# Each chord: semitones above 146.83 Hz (the D below middle C) for the bass and four notes.
CHORDS = [(0, [12, 15, 19, 22]), (-2, [10, 14, 17, 22]), (-4, [8, 12, 15, 20]), (-5, [7, 14, 17, 19])]
LENGTH = int(RATE * BAR * len(CHORDS))
samples = [0.0] * LENGTH


def pitch(semitones):
    return 146.83 * 2 ** (semitones / 12)


def note(start, seconds, frequency, loudness, attack):
    """Adds one note: a sine with a quieter octave above it, swelling in and fading out.
    A note that runs past the end carries on at the beginning, so the loop has no seam."""
    for i in range(int(RATE * seconds)):
        t = i / RATE
        swell = min(1.0, t / attack) * math.exp(-2.2 * t / seconds)
        value = math.sin(2 * math.pi * frequency * t) + 0.25 * math.sin(4 * math.pi * frequency * t)
        samples[(start + i) % LENGTH] += value * swell * loudness


for bar, (bass, notes) in enumerate(CHORDS):
    start = int(bar * BAR * RATE)
    note(start, BAR * 1.2, pitch(bass - 12), 0.30, 0.08)
    # The arpeggio: up through the four notes and back to the second, a quarter second each.
    for step, index in enumerate([0, 1, 2, 3, 2, 1, 2, 3]):
        note(start + int(step * BAR / 8 * RATE), 0.7, pitch(notes[index]), 0.20, 0.02)

peak = max(abs(v) for v in samples)
with wave.open(os.path.join(HERE, "assets", "drift.wav"), "wb") as out:
    out.setnchannels(1)
    out.setsampwidth(2)
    out.setframerate(RATE)
    out.writeframes(b"".join(struct.pack("<h", int(v / peak * 26000)) for v in samples))
print(f"drift.wav: {LENGTH / RATE:.1f} s, {LENGTH * 2 // 1024} KB")
