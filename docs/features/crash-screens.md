# Crash screens

Category: [Features](README.md) › Platform and tools

## What it is

Every failure says what it is: a Rust panic, a CPU fault, a stack overflow, running out
of memory. On the console the message is drawn on the TV over whatever was on screen, and
sent to the development machine if one is listening. A game started from a disc has no
other way to tell you what went wrong.

## Turn it on

Nothing to do: the runtime (`ps2-rt`) installs this in every program, with or without
`Ps2Plugin`. On a PC the message goes to the terminal, on the web to the page's log.

## Smallest example

```sh
./x ps2 oops --release --run     # fails on purpose, in the way assets/oops.txt names
```

```text
FAULT: read from an address that does not exist
address 0x00000010
at 0x0012a4c8 (called from 0x0012a3f0), stack 0x01ffe2a0
(addr2line -e game.elf turns the two code addresses into lines)
```

## Settings and defaults

There is nothing to set. What each failure looks like:

| Failure | Message | Exit status |
|---|---|---|
| A Rust panic | `PANIC: …`, with the file and line | 101 |
| A CPU fault (console only) | `FAULT: …`, with the address and two code addresses | 102 |
| A stack overflow | `stack overflow: the program used more than its 128 KB of stack …`, as a panic | 101 |
| Out of memory | `OUT OF MEMORY: … bytes requested with … of 27262976 in use. A PS2 has no more.`, then a panic | 101 |
| Out of video memory | `out of video memory: …`, as a panic | 101 |

## Blender properties

None: this is set in code.

## Example program

- [`oops`](../examples/oops.md): panics, faults, overflows its stack or runs out of
  memory on purpose, to show each message.
- [`spin`](../examples/spin.md): hangs on purpose, to show that a stuck program cannot
  lock up the console.

## Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

## Cost and limits

- Console status: **run on a real PlayStation 2**.
- The program stops after the message; nothing is recovered.
- The stack is checked once a frame on the console, so an overflow is reported as a
  panic a little after it happened.
- The memory limits are the same on every platform (26 MiB of heap, 4 MB of video
  memory), so these failures show up on a PC first.
- Turning a fault's code addresses into source lines needs the toolchain's `addr2line`
  on the debug build's `.elf`.

## Guide and reference

- Guide: [Troubleshooting: Failures while the game runs](../troubleshooting.md#failures-while-the-game-runs),
  [Performance: Memory budgets](../performance.md#memory-budgets)
- Reference: the exit statuses are in [Testing: The protocol](../testing.md#the-protocol)
- Related features: [Checks that run the same everywhere](self-checks.md),
  [Debugging tools](debug-tools.md), [More memory than a PS2 has](extra-memory.md)
