#!/usr/bin/env python3
"""Writes the pictures and the two tunes of Gleamway into assets/, with nothing but
Python's own library:

    python3 examples/gleamway/make-art.py

Pictures (PNG; the build turns each into a palette texture):
  wall.png   32x32  the stone wall across the hamlet
  gate.png   32x32  the gate in it
  hum.png    32x32  the humming stone beside the gate
  pad.png    32x32  the plate behind the gate that leads on
  panel.png  16x16  the frame of the HUD and of the text box (a nine-slice, border 4)

Tunes (16-bit mono, 24,000 samples a second: the one format music is played from):
  hamlet.wav  the title screen and the first level
  pond.wav    the second level

Everything is worked out from fixed numbers, so the files come out the same every time.
"""
import math, os, struct, wave, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "assets")


def noise(x, y, seed):
    """A number from 0 to 1 that depends only on its arguments."""
    n = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def shade(color, by):
    return tuple(max(0, min(255, int(c * by))) for c in color[:3]) + (color[3] if len(color) > 3 else 255,)


def write_png(name, size, pixel):
    """A PNG of `size` by `size` pixels; `pixel(x, y)` gives (r, g, b, a)."""
    rows = b""
    for y in range(size):
        rows += b"\x00" + b"".join(struct.pack("4B", *pixel(x, y)) for x in range(size))

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(rows, 9))
    png += chunk(b"IEND", b"")
    with open(os.path.join(ASSETS, name), "wb") as out:
        out.write(png)
    print(f"{name}: {size}x{size}, {len(png)} bytes")


def wall(x, y):
    # Courses of stone 8 texels high, every other one shifted by half a stone.
    course = y // 8
    along = (x + (8 if course % 2 else 0)) % 32
    stone = (along // 16, course)
    if y % 8 == 0 or along % 16 == 0:
        return shade((70, 66, 74), 0.9 + 0.2 * noise(x, y, 1))
    tone = 0.8 + 0.3 * noise(stone[0], stone[1], 2) + 0.1 * noise(x, y, 3)
    return shade((150, 144, 132), tone)


def gate(x, y):
    # Upright planks 8 texels wide, with two bands of brass across.
    if 6 <= y < 10 or 22 <= y < 26:
        stud = (x % 8 == 4) and (y % 16 in (7, 8))
        return shade((214, 170, 70), 0.6 if stud else 0.9 + 0.2 * noise(x, y, 4))
    if x % 8 == 0:
        return (50, 32, 22, 255)
    return shade((128, 84, 48), 0.8 + 0.25 * noise(x // 8, 0, 5) + 0.15 * noise(x, y // 3, 6))


def hum(x, y):
    # Dark metal with rings that glow.
    distance = math.hypot(x - 15.5, y - 15.5)
    if distance > 15.5 and (x in (0, 31) or y in (0, 31)):
        return (30, 34, 44, 255)
    glow = 0.5 + 0.5 * math.cos(distance * 1.3)
    if distance < 13 and glow > 0.75:
        return shade((90, 240, 220), 0.7 + 0.3 * glow)
    return shade((52, 60, 78), 0.85 + 0.25 * noise(x, y, 7))


def pad(x, y):
    # A plate with an arrowhead pointing on.
    edge = x < 2 or y < 2 or x > 29 or y > 29
    arrow = abs(x - 15.5) < (y - 6) * 0.6 and 6 <= y < 22
    if edge or arrow:
        return shade((255, 226, 120), 0.9 + 0.1 * noise(x, y, 8))
    return shade((60, 72, 110), 0.85 + 0.2 * noise(x, y, 9))


def panel(x, y):
    # A frame two texels wide with its corners cut, around a dark middle.
    rim = min(x, y, 15 - x, 15 - y)
    corner = (x in (0, 15)) and (y in (0, 15))
    if corner:
        return (0, 0, 0, 0)
    if rim < 2:
        return (236, 214, 150, 255) if rim == 0 else (150, 128, 84, 255)
    return (22, 26, 52, 255)


def write_tune(name, loudness, notes, note_seconds):
    """Sine notes (semitones above 220 Hz; None is a rest) with a soft octave below."""
    rate, edge = 24000, 0.01
    samples = []
    for semitones in notes:
        count = int(rate * note_seconds)
        if semitones is None:
            samples += [0] * count
            continue
        frequency = 220 * 2 ** (semitones / 12)
        for i in range(count):
            swell = min(1.0, i / (rate * edge), (count - 1 - i) / (rate * edge))
            fall = 1.0 - 0.5 * i / count
            wave_now = math.sin(2 * math.pi * frequency * i / rate)
            wave_now += 0.35 * math.sin(math.pi * frequency * i / rate)
            samples.append(int(wave_now / 1.35 * swell * fall * loudness))
    with wave.open(os.path.join(ASSETS, f"{name}.wav"), "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(rate)
        out.writeframes(b"".join(struct.pack("<h", v) for v in samples))
    print(f"{name}.wav: {len(samples) / rate:.1f} s, {len(samples) * 2 // 1024} KB")


write_png("wall.png", 32, wall)
write_png("gate.png", 32, gate)
write_png("hum.png", 32, hum)
write_png("pad.png", 32, pad)
write_png("panel.png", 16, panel)
# A walking tune in a major key, and a slower one that wanders.
write_tune("hamlet", 9000, [7, 11, 14, 11, 12, 16, 19, 16, 9, 12, 16, 12, 14, 11, 7, None], 0.25)
write_tune("pond", 7000, [0, 7, 3, None, 5, 10, 7, None, 3, 7, 2, None, 0, 5, 3, None], 0.3)
