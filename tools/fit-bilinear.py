#!/usr/bin/env python3
"""Fits the graphics chip's smooth (bilinear) texture sampling to a console's dumps.

    python3 tools/fit-bilinear.py <folder>            # bilin.txt and bilin_NN.raw in it
    python3 tools/fit-bilinear.py <folder> --show 12  # more of the pixels that differ
    python3 tools/fit-bilinear.py <folder> --family W # one family only

`examples/bilin` draws every probe twice: smoothed from a tiny texture, and unsmoothed
from a texture that says where its texels are, which gives the chip's own texture
coordinate at every pixel with 6 or 7 fraction bits. This script needs nothing else: for
every pixel it takes the coordinate from the second picture, works out what the first
should show under each combination of the candidate's uncertain choices (the fields of
`Bilinear` in crates/ps2-softgs/src/bilinear.rs), and compares.

    offset   what is taken off a coordinate before it is split, in 1/16 texel (0..15)
    bits     how many bits the weight has (2..6, as far as the probes can show)
    mix      across-down: left with right, then the two rows, each step cut
             down-across: upper with lower first
             taps:        one sum of four texels times their weights, cut once
    round    cut (towards minus infinity) or nearest (half added before the shift)
    choice   which of TEX1's filters counts without mipmaps: mag (MMAG always) or
             by-k (MMIN when K is above zero); only family M asks

For each family of probes (the first letter of a probe's name) it prints which values
reproduce the dump with no pixel differing. When none does, it prints the closest
combinations and the first pixels that differ, with the coordinate, the four texels
and their weights, so that a person can see what the chip does instead.

"Converged" means: the controls (family C) agree, every family has combinations with
no pixel differing, and one combination is among them in every family.

Standard library only. Exit status: 0 converged, 1 not, 2 the files could not be read.
"""
import argparse
import itertools
import os
import struct
import sys
from array import array

MIXES = ("across-down", "down-across", "taps")
ROUNDS = ("cut", "nearest")
CHOICES = ("mag", "by-k")
# The candidate as crates/ps2-softgs/src/bilinear.rs has it (CANDIDATE).
MODEL = (8, 4, "across-down", "cut", "mag")
FAMILIES = {
    "C": "controls, unsmoothed",
    "T": "which texels, where the sample point is",
    "W": "weights, rounding, order",
    "E": "past the edges",
    "P": "palette texture",
    "A": "alpha, alpha test, blending",
    "M": "which of TEX1's filters",
    "F": "corner colour",
}
# Pixels of one probe the search looks at; every pixel is checked afterwards.
SAMPLE = 1500


def fail(message):
    print(f"fit-bilinear: {message}", file=sys.stderr)
    sys.exit(2)


class Probe:
    pass


def read_list(folder):
    """bilin.txt: the window, the textures' texels and one line for each probe."""
    path = os.path.join(folder, "bilin.txt")
    try:
        lines = open(path, encoding="utf-8").read().splitlines()
    except OSError as error:
        fail(f"{path}: {error}")
    if not lines or lines[0] != "bilin 1":
        fail(f"{path}: not a list written by examples/bilin (first line is not 'bilin 1')")
    window = address = None
    textures, probes = {}, []
    at = 1
    while at < len(lines):
        line = lines[at]
        at += 1
        word = line.split(" ", 1)[0]
        if word == "window":
            window = [int(n) for n in line.split()[1:]]
        elif word == "address":
            address = int(line.split()[1])
        elif word == "texture":
            _, number, name, width, height = line.split()
            width, height = int(width), int(height)
            rows = [[int(t, 16) for t in lines[at + row].split()] for row in range(height)]
            if any(len(row) != width for row in rows):
                fail(f"{path}: texture {number} has a row that is not {width} texels")
            at += height
            textures[int(number)] = (name, width, height, [t for row in rows for t in row])
        elif word == "probe":
            fields, name = line[len("probe "):].split(" name=", 1)
            fields = dict(field.split("=", 1) for field in fields.split())
            probe = Probe()
            probe.number = int(fields["n"])
            probe.name = name
            probe.file = fields["file"]
            probe.texture = int(fields["texture"])
            probe.tex1 = int(fields["tex1"], 16)
            probe.stop = tuple(n == "1" for n in fields["stop"].split(","))
            probe.colour = int(fields["colour"], 16)
            probe.least = int(fields["least"])
            probe.blend = fields["blend"] == "1"
            probe.shape = fields["shape"]
            geometry = fields["geom"].split(",")
            if probe.shape == "sprite":
                probe.geometry = [int(n) for n in geometry]
            else:
                corners = [geometry[i:i + 5] for i in range(0, 15, 5)]
                probe.geometry = [
                    (int(x), int(y), int(u), int(v), bits_to_float(int(w, 16)))
                    for x, y, u, v, w in corners
                ]
            probes.append(probe)
        elif word.startswith("#") or not line:
            pass
        else:
            fail(f"{path}: line {at} is not understood: {line}")
    if window is None or address is None or not probes:
        fail(f"{path}: no window, no address texture size or no probes")
    return window, address, textures, probes


def bits_to_float(bits):
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def about(probe, x, y):
    """About where pixel (x, y) looks, in 1/16 texel: the address texture repeats, and
    this tells coordinates apart that differ by whole textures."""
    px, py = x * 16.0, y * 16.0
    if probe.shape == "sprite":
        x0, y0, x1, y1, u0, v0, u1, v1 = probe.geometry
        return (u0 + (u1 - u0) * (px - x0) / (x1 - x0), v0 + (v1 - v0) * (py - y0) / (y1 - y0))
    c = probe.geometry

    def side(a, b):
        return (c[b][0] - c[a][0]) * (py - c[a][1]) - (c[b][1] - c[a][1]) * (px - c[a][0])

    shares = (side(1, 2), side(2, 0), side(0, 1))
    u = sum(share * corner[2] / corner[4] for share, corner in zip(shares, c))
    v = sum(share * corner[3] / corner[4] for share, corner in zip(shares, c))
    q = sum(share / corner[4] for share, corner in zip(shares, c))
    return (u / q, v / q) if q else (0.0, 0.0)


def load(folder, window, address, textures, probe):
    """Reads a probe's two pictures and lists its pixels as (x, y, u, v, drawn), u and v
    with the fraction bits the address texture gives."""
    _, _, width, height = window
    path = os.path.join(folder, probe.file)
    try:
        data = open(path, "rb").read()
    except OSError as error:
        fail(f"{path}: {error}")
    if len(data) != 2 * 4 * width * height:
        fail(f"{path}: {len(data)} bytes, expected two pictures of {width} by {height}")
    words = array("I")
    words.frombytes(data)
    if sys.byteorder == "big":
        words.byteswap()
    shown, places = words[:width * height], words[width * height:]
    _, probe.width, probe.height, probe.texels = textures[probe.texture]
    probe.bits_u = (address // probe.width).bit_length() - 1
    probe.bits_v = (address // probe.height).bit_length() - 1
    probe.ground = shown[-1]
    probe.cells, probe.stray = [], []
    for y in range(height):
        for x in range(width):
            place, got = places[y * width + x], shown[y * width + x]
            if not place >> 16 & 0x40:
                # Not drawn in the picture of places: it must not be drawn here either.
                if got != probe.ground:
                    probe.stray.append((x, y, got))
                continue
            u = place & 0xFF | (place >> 16 & 1) << 8
            v = place >> 8 & 0xFF | (place >> 17 & 1) << 8
            near_u, near_v = about(probe, x, y)
            near_u = int(near_u * (1 << probe.bits_u) / 16)
            near_v = int(near_v * (1 << probe.bits_v) / 16)
            u += (near_u - u + address // 2) // address * address
            v += (near_v - v + address // 2) // address * address
            probe.cells.append((x, y, u, v, got))


def is_linear(probe, choice):
    mag, minify = probe.tex1 >> 5 & 1 == 1, probe.tex1 >> 6 & 7 == 1
    if choice == "mag":
        return mag
    k = probe.tex1 >> 32 & 0xFFF
    k -= 0x1000 if k & 0x800 else 0
    return minify if k > 0 else mag


def taps(probe, params, u, v):
    """The four texels (after the edges) and the two weights of a coordinate."""
    offset, bits = params[0], params[1]
    moved_u = u - (offset << (probe.bits_u - 4))
    moved_v = v - (offset << (probe.bits_v - 4))
    u0, v0 = moved_u >> probe.bits_u, moved_v >> probe.bits_v
    across = (moved_u & ((1 << probe.bits_u) - 1)) >> (probe.bits_u - bits)
    down = (moved_v & ((1 << probe.bits_v) - 1)) >> (probe.bits_v - bits)
    return (u0, v0), across, down, [texel(probe, u0 + i, v0 + j) for j in (0, 1) for i in (0, 1)]


def texel(probe, u, v):
    u = min(max(u, 0), probe.width - 1) if probe.stop[0] else u & (probe.width - 1)
    v = min(max(v, 0), probe.height - 1) if probe.stop[1] else v & (probe.height - 1)
    return probe.texels[v * probe.width + u]


def mixed(params, texels, across, down):
    _, bits, mix, rounding, _ = params
    one = 1 << bits
    result = 0
    for shift in (0, 8, 16, 24):
        ul, ur, ll, lr = (t >> shift & 0xFF for t in texels)
        if mix == "taps":
            half = 1 << (2 * bits - 1) if rounding == "nearest" else 0
            value = (ul * (one - across) * (one - down) + ur * across * (one - down)
                     + ll * (one - across) * down + lr * across * down + half) >> (2 * bits)
        else:
            half = 1 << (bits - 1) if rounding == "nearest" else 0
            if mix == "across-down":
                first = ul + (((ur - ul) * across + half) >> bits)
                second = ll + (((lr - ll) * across + half) >> bits)
                value = first + (((second - first) * down + half) >> bits)
            else:
                first = ul + (((ll - ul) * down + half) >> bits)
                second = ur + (((lr - ur) * down + half) >> bits)
                value = first + (((second - first) * across + half) >> bits)
        result |= (value & 0xFF) << shift
    return result


def finished(probe, sample):
    """A texel times the corner colour, the alpha test, the blend: all measured before."""
    colour, under = probe.colour, probe.ground
    alpha = min((sample >> 24) * (colour >> 24) >> 7, 255)
    if alpha < probe.least:
        return under
    result = alpha << 24
    for shift in (0, 8, 16):
        value = min((sample >> shift & 0xFF) * (colour >> shift & 0xFF) >> 7, 255)
        if probe.blend:
            below = under >> shift & 0xFF
            value = min(max(((value - below) * alpha >> 7) + below, 0), 255)
        result |= value << shift
    return result


def expected(probe, params, u, v):
    if is_linear(probe, params[4]):
        _, across, down, texels = taps(probe, params, u, v)
        return finished(probe, mixed(params, texels, across, down))
    return finished(probe, texel(probe, u >> probe.bits_u, v >> probe.bits_v))


def differing(probes, params, cells_of, limit=None):
    """How many pixels differ under `params`; stops counting past `limit`."""
    count = 0
    for probe in probes:
        for _, _, u, v, got in cells_of(probe):
            if expected(probe, params, u, v) != got:
                count += 1
                if limit is not None and count > limit:
                    return count
    return count


def sample_of(probe):
    step = max(1, len(probe.cells) // SAMPLE)
    # A step that is not a multiple of the picture's width, so that the sample does not
    # fall into columns: 16 pixels are one texel in most probes.
    step += 1 if step % 2 == 0 else 0
    return probe.cells[::step]


def describe(params, asks_choice=True):
    offset, bits, mix, rounding, choice = params
    text = f"offset {offset}/16, {bits} bits, {mix}, {rounding}"
    return text + (f", {choice}" if asks_choice else "")


def largest_step(probes, params):
    worst = 0
    for probe in probes:
        for _, _, u, v, got in probe.cells:
            want = expected(probe, params, u, v)
            if want != got:
                worst = max(worst, max(abs((want >> s & 0xFF) - (got >> s & 0xFF)) for s in (0, 8, 16, 24)))
    return worst


def show_differences(probes, params, show):
    """The first pixels that differ, with all that went into them."""
    left = show
    for probe in probes:
        if left == 0:
            return
        for x, y, u, v, got in probe.cells:
            want = expected(probe, params, u, v)
            if want == got:
                continue
            fu, fv = 1 << probe.bits_u, 1 << probe.bits_v
            print(f"      probe {probe.number:02} ({probe.name}), pixel ({x}, {y}):")
            print(f"        looks at u {u // fu} + {u % fu}/{fu}, v {v // fv} + {v % fv}/{fv}"
                  f"   dump {got:08x}, this combination {want:08x}   (AABBGGRR)")
            if is_linear(probe, params[4]):
                (u0, v0), across, down, texels = taps(probe, params, u, v)
                one = 1 << params[1]
                print(f"        texels ({u0}, {v0}) {texels[0]:08x}  ({u0 + 1}, {v0}) {texels[1]:08x}"
                      f"  ({u0}, {v0 + 1}) {texels[2]:08x}  ({u0 + 1}, {v0 + 1}) {texels[3]:08x}")
                print(f"        weights: across {across}/{one}, down {down}/{one}"
                      f"   corner colour {probe.colour:08x}, ground {probe.ground:08x}")
            else:
                print(f"        unsmoothed under this combination: texel ({u >> probe.bits_u}, {v >> probe.bits_v})")
            left -= 1
            if left == 0:
                return


def fit(letter, probes, show):
    """Tries every combination on one family. Returns the set that reproduces it."""
    pixels = sum(len(probe.cells) for probe in probes)
    print(f"\n{letter}  {FAMILIES.get(letter, '')}: {len(probes)} probes, {pixels} pixels")
    stray = sum(len(probe.stray) for probe in probes)
    if stray:
        probe = next(probe for probe in probes if probe.stray)
        x, y, got = probe.stray[0]
        print(f"   {stray} pixels are drawn in the smoothed picture and not in the picture of places,"
              f" first: probe {probe.number:02} ({x}, {y}) {got:08x}")
    empty = [probe for probe in probes if not probe.cells]
    for probe in empty:
        print(f"   probe {probe.number:02} ({probe.name}) drew nothing")

    if letter == "C":
        count = differing(probes, MODEL, lambda probe: probe.cells)
        print(f"   unsmoothed texels against the places read back: {count} differ")
        if count:
            print("   The method itself fails here: fix this before believing any other family.")
            show_differences(probes, MODEL, show)
        return None if count or stray or empty else "controls"

    # What this family can tell apart.
    most_bits = min(min(probe.bits_u, probe.bits_v) for probe in probes)
    widths = [bits for bits in (2, 3, 4, 5, 6) if bits <= most_bits]
    asks_choice = any(is_linear(probe, "mag") != is_linear(probe, "by-k") for probe in probes)
    choices = CHOICES if asks_choice else CHOICES[:1]
    combinations = list(itertools.product(range(16), widths, MIXES, ROUNDS, choices))
    # The model's own first, so that the others stop early when it fits.
    combinations.sort(key=lambda params: params != MODEL)

    model = differing(probes, MODEL, lambda probe: probe.cells)
    print(f"   the candidate in the model ({describe(MODEL, asks_choice)}): {model} differ")

    # Search on a sample, counting no further than the third best so far.
    scores, best = [], []
    for params in combinations:
        limit = best[2] if len(best) == 3 else None
        count = differing(probes, params, sample_of, limit)
        scores.append((count, params))
        best = sorted(best + [count])[:3]
    # Then every pixel, for those the sample could not tell from exact.
    exact = [params for count, params in scores if count == 0]
    exact = [params for params in exact if differing(probes, params, lambda probe: probe.cells, 0) == 0]
    tried = f"{len(combinations)} combinations (weights of up to {most_bits} bits"
    tried += ")" if asks_choice else "; the choice of filter is not asked here)"
    if exact:
        print(f"   {len(exact)} of {tried} reproduce the dump with no pixel differing:")
        for name, index in (("offset", 0), ("bits", 1), ("mix", 2), ("round", 3), ("choice", 4)):
            if index == 4 and not asks_choice:
                continue
            values = sorted({params[index] for params in exact}, key=str)
            print(f"     {name:7} {' '.join(str(value) for value in values)}")
        if len(exact) <= 6:
            for params in exact:
                print(f"     = {describe(params, asks_choice)}")
        if stray or empty:
            print("   but the two pictures do not cover the same pixels: not counted as reproduced")
            return None
        return {params if asks_choice else params[:4] + (None,) for params in exact}
    print(f"   NONE of {tried} reproduces the dump. The closest:")
    closest = sorted(scores)[:3]
    for _, params in closest:
        count = differing(probes, params, lambda probe: probe.cells)
        print(f"     {describe(params, asks_choice)}: {count} of {pixels} pixels differ,"
              f" by {largest_step(probes, params)} at most in a channel")
    print(f"   The first pixels that differ under {describe(closest[0][1], asks_choice)}:")
    show_differences(probes, closest[0][1], show)
    return None


def main():
    parser = argparse.ArgumentParser(description="Fits bilinear sampling to the dumps of examples/bilin.")
    parser.add_argument("folder", help="where bilin.txt and bilin_NN.raw are")
    parser.add_argument("--show", type=int, default=4, help="how many differing pixels to print (default 4)")
    parser.add_argument("--family", help="one family only (its letter)")
    arguments = parser.parse_args()

    window, address, textures, probes = read_list(arguments.folder)
    for probe in probes:
        load(arguments.folder, window, address, textures, probe)
    print(f"{len(probes)} probes from {arguments.folder}")
    families = {}
    for probe in probes:
        families.setdefault(probe.name[0], []).append(probe)
    if arguments.family:
        families = {letter: group for letter, group in families.items() if letter == arguments.family}
        if not families:
            fail(f"no probe of family {arguments.family}")

    results = {letter: fit(letter, group, arguments.show) for letter, group in families.items()}

    print("\nAll families:")
    failed = [letter for letter, result in results.items() if result is None]
    if failed:
        print(f"   NOT CONVERGED: nothing reproduces {' '.join(failed)}.")
        print("   Write down what the pixels above show in the research notes; leave the feature out.")
        return 1
    # One combination for all: a family that does not ask about the filter takes either.
    fitted = [result for result in results.values() if result != "controls"]
    common = []
    for params in itertools.product(range(16), (2, 3, 4, 5, 6), MIXES, ROUNDS, CHOICES):
        if all(params in result or params[:4] + (None,) in result for result in fitted):
            common.append(params)
    asked = any(params[4] is not None for result in fitted for params in result)
    if not asked:
        common = [params for params in common if params[4] == MODEL[4]]
    if not common:
        print("   NOT CONVERGED: every family is reproduced, but by no one combination for all.")
        return 1
    for params in common:
        print(f"   {describe(params, asked)}")
    if len(common) > 1:
        print("   More than one combination fits everything: the probes cannot tell them apart.")
        print("   Add a probe that can before porting (they differ somewhere: see the unit tests")
        print("   of crates/ps2-softgs/src/bilinear.rs for texels and weights where they do).")
        return 1
    if "C" not in results:
        print("   (the controls were not looked at)")
    print("   CONVERGED" + (": the model's candidate is the chip's." if common[0] == MODEL else
                            ": set CANDIDATE in crates/ps2-softgs/src/bilinear.rs to this."))
    if not asked:
        print("   (which of TEX1's filters counts was not asked: family M is missing)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
