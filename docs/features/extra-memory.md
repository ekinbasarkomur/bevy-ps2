# More memory than a PS2 has

Category: [Features](README.md) › Platform and tools

## What it is

A PC or web build keeps a PlayStation 2's limits: 32 MB of memory and 4 MB of video
memory. For experiments while developing (a level before its textures have been cut
down, say) both can be raised on purpose. It is not a console, and what fits then says
nothing about one.

## Turn it on

Set an environment variable on a PC, an option in the page's address on the web, or a key
in the game's `Cargo.toml`. It is off by default, and the console build ignores all of it.

## Smallest example

```sh
PS2_RAM_MB=64 PS2_VRAM_MB=8 ./x pc game --run     # or ?ram=64&vram=8 in the page's address
```

```toml
[package.metadata.ps2]
ram_mb = 64     # a PS2 has 32
vram_mb = 8     # a PS2 has 4
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `PS2_RAM_MB` (PC), `?ram=` (web) | 32, or the game's `ram_mb` | The pretended machine's whole memory in megabytes, 32 to 1024 |
| `PS2_VRAM_MB` (PC), `?vram=` (web) | 4, or the game's `vram_mb` | All of video memory in whole megabytes, 4 to 64 |
| `ram_mb`, `vram_mb` in `Cargo.toml` | 32, 4 | The game's own sizes; a variable or an address option wins |
| `Display::video_memory_kb()` | 4096 | The size in force |
| `Display::free_texture_kb()` | | Reports the larger space |

A run with anything but a PS2's sizes prints a line saying so, for example
`Video memory set to 8 MB (a PS2 has 4): what fits now may not fit on the console`.

## Blender properties

None: this is set in code.

## Example program

- [`bigvram`](../examples/bigvram.md): seventeen textures, over 4 MB of them, with 8 MB;
  three with a PS2's 4 MB. It runs both ways and says which.

## Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

## Cost and limits

- Console status: not for the console, by its nature: there it is always 32 MB and
  4 MB, and `./x ps2` says so in one line. What was checked on a PC and the web is that
  a build with nothing set is unchanged.
- A game that sets `ram_mb` or `vram_mb` no longer proves that it fits a console.
- 4 MB is the most a real graphics chip's registers can address; past that the software
  model reads the rest of a texture's address from bits a console ignores.
- A value outside the range, or not a number, is refused with a line that says so.
- The extra video memory is not taken from the game's heap.

## Guide and reference

- Guide: [Three platforms: More video memory than a PS2 has](../PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments),
  [a game's own sizes](../PLATFORMS.md#a-games-own-sizes)
- Reference: [`Display`](../reference.md#display),
  [Settings: keys in a game's `Cargo.toml`](../settings.md#2-keys-in-a-games-cargotoml),
  [environment variables](../settings.md#3-environment-variables)
- Related features: [A window on the PC build](pc-window.md),
  [Crash screens](crash-screens.md)
