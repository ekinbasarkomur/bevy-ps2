# Billboards, level of detail, mixed animations, many copies (`extras`)

Ran on a PAL console on 27 December 2026: 19 of 19 checks, picture 0x83e7f05f (a PC
0x45d6fbfa: textured meshes are not exact in every pixel). Billboards agree in depth with
the vector unit's meshes; the leans were 0.861, 0.886 and 0.872. The scene itself took
6.2 ms of work a frame.

**500 crates on screen do not fit a frame** (20 ms): 21.8 ms as entities, 21.8 as one
`Instances`, 18.8 as one mesh (queueing 9.0, 9.0 and 1.5 ms; 593, 593 and 94 meshes to the
vector unit). docs/models.md has only a PC's figures.

## By eye (`extras`, the first nine seconds and after)

- The camera goes round for three seconds: the three magenta cards and the cyan one stay
  square to the screen, the magenta ones standing on the ground.
- The yellow card inside the dark blue box never shows. The white soft card lets the ground
  through. The small card flips between red and blue.
- The rock slides away and back (seconds 3 to 7): coarser twice and finer twice, no flicker.
- The fish: gentle idle, a livelier mix, a full swim, then it rolls over. The orange box
  stays on its fin.
- No sparkle along the edges of billboards against the crates behind them.

## Not checked on a console

- A billboard partly off the left or top of the screen (cut on the CPU).
- What billboards and the double sampling of a blend cost by themselves.
