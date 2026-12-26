# `vu1test`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

The vector unit step by step: it runs both of the unit's programs (one white light;
coloured lights) on a few triangles, compares what they wrote with the Rust reference, and
checks the picture.

## Picture

![The example vu1test on screen](../images/examples/vu1test.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc vu1test --run` |
| In a browser | `./x web vu1test --run` |
| On a console | `./x ps2 vu1test --release --run` |
| Its checks | `./x pc vu1test --test`, `./x web vu1test --test`, `./x ps2 vu1test --release --test` |

## Controls

None: it runs its steps and ends.

## What it checks

20 checks in a run on a PC (`./x pc vu1test --test`); the program prints each with `ok` or
`FAIL`:

- VU1 accepts its program
- VU1 ran the batch
- VU1 and the GS are idle afterwards
- a batch with coloured lights knows it
- the batch says what its program will send
- VU1 ran the lit batch
- VU1 and the GS are idle after the lit batch
- VU1 takes the programs with fog
- VU1 takes the programs with fog
- red triangle at the centre
- green triangle up and to the right
- a surface turned from the light is half as bright
- a triangle facing away is not drawn
- triangles reaching in front of near, beyond far, or off to the side are skipped
- a triangle crossing the far distance is still drawn
- a lit surface adds its lights' colours to the sky's and the ground's
- a tilted surface gets each light by how it faces it, and more sky than ground
- light stronger than full stops at full, times the corner's own colour
- the lit program skips what faces away or reaches outside
- background elsewhere

The source has 25 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Fog by distance](../features/fog.md) | `Fog` at `src/lib.rs` line 252 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 26 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/vu1test/src/lib.rs`.

## See also

- Guide: [Architecture](../ARCHITECTURE.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
