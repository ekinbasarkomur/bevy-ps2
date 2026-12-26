# `files`

Category: [Examples](README.md) › Saving and files

## What it shows

File access: it writes a file on the development machine, reads it back and compares.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc files --run` |
| In a browser | `./x web files --run` |
| On a console | `./x ps2 files --release --run` |
| Its checks | `./x pc files --test`, `./x web files --test`, `./x ps2 files --release --test` |

## Controls

None: it prints its lines and ends.

## What it checks

6 checks in a run on a PC (`./x pc files --test`); the program prints each with `ok` or
`FAIL`:

- write host: file
- read it back
- contents identical
- empty file round trip
- missing file is an error
- a device this machine lacks is an error

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 16 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 11 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/files/src/lib.rs`.

## See also

- Guide: [Reading and writing files
  directly](../assets.md#reading-and-writing-files-directly)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
