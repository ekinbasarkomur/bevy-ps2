# `triangle`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

The first picture: a shaded triangle and a flat rectangle on a dark blue background. Then
it reads the framebuffer back and checks pixels exactly.

## Picture

![The example triangle on screen](../images/examples/triangle.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc triangle --run` |
| In a browser | `./x web triangle --run` |
| On a console | `./x ps2 triangle --release --run` |
| Its checks | `./x pc triangle --test`, `./x web triangle --test`, `./x ps2 triangle --release --test` |

## Controls

None: it draws, checks and ends.

## What it checks

5 checks (`./x pc triangle --test`); the program prints each with `ok` or `FAIL`:

- corner is background
- bottom-right is background
- rectangle inside is orange
- rectangle edge is exclusive
- triangle centre is blended, not background

## Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 51 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 52 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/triangle/src/lib.rs`.

## See also

- Guide: [Checking the picture](../testing.md#checking-the-picture)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
