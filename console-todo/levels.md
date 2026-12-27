# Levels and loading (`levels`)

Ran on a PAL console on 27 December 2026: 20 of 20 checks; picture 0x84c22d6b (a PC printed
another number; two surfaces in it share a depth, so it depends on the drawing order: do
not pin it). Memory is the same every second visit (884,787 and 915,868 B of heap, 873 and
880 KB of video memory free), the loading screens were up 15 and 10 frames, 4.9 ms of work
a frame. The loader's code has been rearranged since: **not run again**.

## By eye (`levels`)

- A dark screen with `LOADING` and a bar that fills in steps; then the hamlet with two gems
  turning over its lanterns, and a line of text with the free video memory. Then the pond
  with a lantern over each of its four stepping stones. Twelve visits; then ✕ switches.
- Top, left of the middle: a small square picture on the first visit only. From the second
  on that spot shows the level behind it: no flicker, no garbage.
- No white square in the middle of the screen, no magenta cube, nothing left over from the
  level before, no wrong textures.
- Press ✕ quickly many times, also while the bar is filling: it keeps switching.

## From a disc image

- `File::size` on `cdrom0:`, and reading a file in 64 KB pieces from a disc.
- With a stopwatch: how long does a level take over the network, and from a disc? If single
  frames visibly hang, add a `println!` of `stats.period_micros` in `loading_screen`. For
  docs/levels.md, sections 4 and 7.
- Whether music from a file keeps playing while a level loads (`gleamway` does both;
  expected to stutter when a read is slow).

## Not a console matter

- Markers and templates were tried with levels whose objects already had names; no new
  Blender file was made for it.
