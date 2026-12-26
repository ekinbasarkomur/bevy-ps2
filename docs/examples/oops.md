# `oops`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A program that fails on purpose, to show what each kind of failure looks like on the TV: a
panic, a CPU fault, a stack overflow or running out of memory.

## Picture

![The example oops on screen](../images/examples/oops.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc oops --run` |
| In a browser | `./x web oops --run` |
| On a console | `./x ps2 oops --release --run` |
| Its checks | `./x pc oops --test`, `./x web oops --test`, `./x ps2 oops --release --test` |

## Controls

None.

## What it checks

No named checks. None: it fails on purpose, with status 101 or 102. The sweeps of every
example leave it out on a PC and on the web

## Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/oops.txt` |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 35 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/oops/assets/`. The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/oops/src/lib.rs`; `assets/oops.txt` names the way it fails: `panic`, `fault`,
`stack` or `memory`.

## See also

- Guide: [Failures while the game runs](../troubleshooting.md#failures-while-the-game-runs)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
