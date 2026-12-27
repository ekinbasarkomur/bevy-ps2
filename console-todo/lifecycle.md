# How a game runs (`examples/lifecycle`, docs/lifecycle)

Ran on a PAL console on 27 December 2026 at 50 Hz: 35 of 35 checks. One frame of `Time` is
20 ms, the half-second timer rang in frame 46, the whispers were heard as `[(40, 39)]`, and
"left ran before right 19 times, after it 1 times", all as on a PC.

## By hand (`lifecycle`, after its script of two seconds)

- START begins, ✕ catches a star, START pauses and resumes, three stars end the game,
  START goes back to the title.
- The list on the left changes only in a frame in which a state changed.

## At 60 Hz

- 35 checks; the lines must read 16.666666 ms and `[52]`, and `[(40, 39)]` as before.

## For the docs

- docs/lifecycle/README.md: the two numbers of `left` and `right`.
