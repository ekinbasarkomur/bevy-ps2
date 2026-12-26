# `ecs-bench`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

How much Bevy costs on the PS2: the frame time and memory of Bevy's `App` and ECS, empty
and then with 1000 and 5000 moving entities.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ecs-bench --run` |
| In a browser | `./x web ecs-bench --run` |
| On a console | `./x ps2 ecs-bench --release --run` |
| Its checks | `./x pc ecs-bench --test`, `./x web ecs-bench --test`, `./x ps2 ecs-bench --release --test` |

## Controls

None: it prints its lines and ends.

## What it checks

3 checks (`./x pc ecs-bench --test`); the program prints each with `ok` or `FAIL`:

- 5000 entities exist
- movement system updated every entity
- empty frame fits a 60 Hz budget

## Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 37 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/ecs-bench/src/lib.rs`.

## See also

- Guide: [What things cost](../performance.md#what-things-cost)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
