# Third-party software

bevy-ps2 itself is under the [MIT licence](LICENSE). A game built with it contains, or
is handed out together with, other people's software under their own licences. This
page lists all of it, says where each piece ends up, and then says what that means when
you release a game.

It was put together by reading the build (`./x`, `tools/link.mk`), the linked programs'
symbol tables, `cargo metadata` and the upstream sources' licence headers. It is a
careful reading, **not legal advice**; for a commercial release, have someone qualified
look at it. Corrections are welcome.

## What is in a PS2 program

A PS2 program (`.elf`) built by `./x ps2` is one statically linked file. Besides your
game and this engine it contains:

| Piece | Where from | Licence | In which programs |
|---|---|---|---|
| Start-up code (`crt0`), `libkernel`, `libcglue`, `libpthreadglue` | [PS2SDK](https://github.com/ps2dev/ps2sdk) | Academic Free License 2.0 | all |
| `libdebug` (the text screen for panics, framebuffer readback) | PS2SDK | Academic Free License 2.0 | all |
| `libpad` (controllers) | PS2SDK | Academic Free License 2.0 | those that use controllers (every `Ps2Plugin` game) |
| `libmc` (asking the memory card for its state and free room) | PS2SDK, `ee/rpc/memorycard` | Academic Free License 2.0 | those that use `Saves` |
| `libaudsrv` (the client side of the sound driver) | PS2SDK, `ee/rpc/audsrv` | **GNU Library General Public License 2** | those that use sound (every `Ps2Plugin` game) |
| `libpthread` | [pthread-embedded](https://github.com/ps2dev/pthread-embedded), pulled in by the toolchain's default libraries | **GNU Lesser General Public License 2.1** | all (its symbols are present even in `examples/hello`) |
| `libc`, `libm` | [newlib](https://sourceware.org/newlib/) as built by ps2dev | a collection of BSD-style and other permissive licences (`COPYING.NEWLIB` in its source) | all |
| `libgcc` | GCC (15.2 in the image this was checked with) | GPL 3 or later **with the GCC Runtime Library Exception** | all |
| `core`, `alloc`, `compiler_builtins` | the Rust project | MIT OR Apache-2.0 (parts of `compiler_builtins` come from LLVM's compiler-rt: Apache-2.0 WITH LLVM-exception, earlier parts NCSA/MIT) | all |
| Rust crates from crates.io | see [below](#rust-crates) | MIT, Apache-2.0, Zlib, in various combinations | those that use Bevy |

Loaded at run time, not part of the program:

| Piece | Where from | Licence | How it is distributed |
|---|---|---|---|
| `audsrv.irx`, the sound driver for the console's I/O processor | PS2SDK, `iop/sound/audsrv`, copied unchanged out of the toolchain image | **GNU Library General Public License 2** | as a separate file: next to the program, and as `AUDSRV.IRX` on a disc image |
| `SIO2MAN`, `PADMAN`, `LIBSD` and the rest of the BIOS | the console's own ROM | Sony's | not distributed at all: they are in every console |

The PC and web builds contain none of PS2SDK. They contain the Rust standard library
(MIT OR Apache-2.0) and the same crates.

## Rust crates

What `cargo tree -e normal,no-proc-macro` lists for a game that uses everything
(`examples/menu`, which adds `bevy_state`), by licence. Build-time-only crates (procedural
macros and their dependencies) are not part of a program and are left out.

| Licence | Crates |
|---|---|
| MIT OR Apache-2.0 | arrayvec 0.7.9, async-task 4.8.0, atomic-waker 1.1.2, bevy_app 0.20.1, bevy_curve 0.20.1, bevy_ecs 0.20.1, bevy_input 0.20.1, bevy_math 0.20.1, bevy_platform 0.20.1, bevy_ptr 0.20.1, bevy_state 0.20.1, bevy_tasks 0.20.1, bevy_time 0.20.1, bevy_transform 0.20.1, bevy_utils 0.20.1, bitflags 2.13.2, bumpalo 3.20.4, concurrent-queue 2.5.0, critical-section 1.2.0, crossbeam-queue 0.3.14, crossbeam-utils 0.8.23, disqualified 1.1.0, downcast-rs 2.0.2, either 1.19.0, equivalent 1.0.3, fixedbitset 0.5.9, futures-core 0.3.34, futures-lite 2.7.0, glam 0.33.12, hashbrown 0.16.1, hashbrown 0.17.2, indexmap 2.15.0, itertools 0.14.0, log 0.4.35, nonmax 0.5.5, num-traits 0.2.19, pin-project-lite 0.2.19, smallvec 1.16.6, thiserror 2.0.21 |
| MIT | derive_more 2.1.1, libm 0.2.16, spin 0.12.3 |
| Apache-2.0 | approx 0.5.1 |
| Zlib | foldhash 0.2.0, slotmap 1.1.1 |
| Zlib OR MIT OR Apache-2.0 | bytemuck 1.25.2 | |

bevy_input 0.20.1 is built from `patches/bevy_input`, the crates.io source with a
one-line fix so that it builds without reflection (`patches/bevy_input/PATCH.md`); its
licence is unchanged. A game that turns on `bevy_ps2`'s `reflect` feature also links
bevy_reflect 0.20.1, erased-serde 0.4.12, serde 1.0.230, serde_core 1.0.230 and typeid
1.0.3 (MIT OR Apache-2.0).

Only `examples/trial-bullet` ([the physics trial](docs/physics-trial.md)) uses
bullet-physics 0.3.0 with its parts bullet-collision, bullet-dynamics and bullet-math 0.3.0
(Zlib); no other program links them.

Some of these crates are used in a patched copy, kept in this repository under
`patches/<crate>/` with the crate's own licence files; `PATCH.md` in each says what
changed and why. The licence is the original crate's:

| Crate | Licence | Change |
|---|---|---|
| bevy_ecs 0.20.1 | MIT OR Apache-2.0 | What does not depend on a type is compiled once, for smaller programs ([PATCH.md](patches/bevy_ecs/PATCH.md)) |
| bevy_transform 0.20.1 | MIT OR Apache-2.0 | `#[repr(C)]` on `Transform` ([PATCH.md](patches/bevy_transform/PATCH.md)) |

Every one of them is permissive. `cargo metadata --format-version 1` gives the list for
your own game, with each crate's licence and repository.

## The PC build's window

`./x pc <game> --run` builds the game with the `window` feature of `bevy_ps2`, which adds
two crates and what they depend on. They are in PC programs built that way only: never
in a PS2 program, a web build, a test, or a plain `./x pc <game>` build.

| Crate | What for | Licence |
|---|---|---|
| [minifb](https://github.com/emoon/rust_minifb) 0.29 | the window and the keyboard | MIT OR Apache-2.0 |
| [cpal](https://github.com/RustAudio/cpal) 0.18 | the sound device | Apache-2.0 |

What they bring along (`cargo tree -p bevy_ps2 --features window -e normal,no-proc-macro`,
for macOS on Apple silicon and for x86-64 Linux), by licence:

| Licence | Crates |
|---|---|
| MIT OR Apache-2.0 | alsa 0.11.0 (Linux), cfg-if 1.0.5 (Linux), coreaudio-rs 0.14.2 (macOS), dasp_sample 0.11.0, downcast-rs 1.2.1 (Linux), fastrand 2.5.0 (Linux), getrandom 0.4.4 (Linux), lazy_static 1.5.1 (Linux), libc 0.2.191, once_cell 1.21.4 (Linux), scoped-tls 1.0.1 (Linux), tempfile 3.27.0 (Linux), web-time 1.1.0 |
| MIT | alsa-sys 0.4.0 (Linux), block2 0.6.2 (macOS), dlib 0.5.3 (Linux), objc2 0.6.5 (macOS), objc2-encode 4.1.0 (macOS), objc2-foundation 0.3.2 (macOS), wayland-backend 0.3.17 (Linux), wayland-client 0.31.15 (Linux), wayland-cursor 0.31.14 (Linux), wayland-protocols 0.32.13 (Linux), wayland-sys 0.31.11 (Linux), x11-dl 2.21.0 (Linux), xcursor 0.3.12 (Linux) |
| Zlib OR Apache-2.0 OR MIT | dispatch2 0.3.1 (macOS), objc2-audio-toolbox 0.3.2 (macOS), objc2-core-audio 0.3.2 (macOS), objc2-core-audio-types 0.3.2 (macOS), objc2-core-foundation 0.3.2 (macOS), raw-window-handle 0.6.2 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux-raw-sys 0.12.1 (Linux), rustix 1.1.6 (Linux) |
| BSD-2-Clause OR MIT OR Apache-2.0 | mach2 0.6.0 (macOS) |
| ISC | libloading 0.8.9 (Linux) |

On Linux the program also loads the system's own libraries at run time (X11 or Wayland,
libxkbcommon, and ALSA's `libasound`, which is LGPL 2.1); they are the system's, and
nothing of them is in the program.

## Ideas and approaches

- **[ps2-rust](https://github.com/danielnuld/ps2-rust)**, MIT License, Copyright (c) 2026
  Daniel Noé. The target description (`ps2-ee.json`), the hardware-float routines in
  `crates/ps2-rt/src/float.rs` and the float-compare fix-up in `tools/r5900-fixup.py`
  follow that project's approach.
- **[ps2tek](https://psi-rockin.github.io/ps2tek/)**: the public hardware documentation
  the graphics code was written from. `crates/ps2-sys` declares PS2SDK's functions after
  its headers.
- **[QOI](https://qoiformat.org)**: the image format. The decoder and encoder in
  `crates/ps2-image` and `tools/qoi.py` are this project's own, written from the public
  specification.

Nothing here comes from Sony's development kits or from leaked material, and
contributions that do are not accepted ([CONTRIBUTING.md](CONTRIBUTING.md)).

## Art, sound and fonts in this repository

Everything in `examples/` and `docs/images/` was made for this project and is under the
project's MIT licence:

- the Blender files (`examples/*/art/*.blend`) and their exports (`assets/**/*.glb`),
  built from scratch by scripts;
- pictures (`.qoi`) and sounds (`.wav`) written by the `make-*.py` scripts beside them,
  from formulas;
- the built-in 5x7 font (`crates/ps2-gs/src/font.rs`), this project's own design;
- the save icon (a gem), generated in `crates/bevy_ps2/src/saves.rs`;
- the photographs and captures in `docs/images/`, taken of this project's programs.

No third-party fonts, textures, models, samples or music are included.

## Releasing a game

What follows from the above when you give a game to other people. "Release" means any
copy that leaves your hands: a download, a disc image, a build artifact.

**1. Your own code and this engine.** Keep the MIT notice: include `LICENSE` (or its
text) with what you hand out. Your game's own code can be under any licence you like.

**2. PS2SDK (Academic Free License 2.0).** The AFL allows commercial and closed use. It
asks that copyright notices stay in the source and that the licence's attribution
terms are respected. Say in your game's documentation or credits that it is built with
PS2SDK (ps2dev), with a link.

**3. The two LGPL libraries linked into the program** (`libaudsrv`, LGPL 2; pthread-embedded,
LGPL 2.1). Statically linking LGPL code into a program that is not itself open means
the recipient must be able to **relink your game against a changed version of those
libraries**. In practice, one of:

   - release your game's source code under a licence that allows this (then you are
     done: anyone can rebuild); or
   - offer, with the game, the object code needed to relink it: the Rust static library
     `target/ps2-ee/release/lib<game>.a` plus `tools/link.mk` and a note on the
     toolchain used is exactly that, since the last build step is one link command;

   and in both cases say that the game uses these libraries, include a copy of the
   LGPL, and tell people where the libraries' source is (PS2SDK and pthread-embedded at
   github.com/ps2dev, at the versions in the toolchain image you built with).

**4. `audsrv.irx`** is shipped as a separate, unmodified file, which the LGPL treats
more simply: include the LGPL text, say that the file is PS2SDK's audsrv, and point to
its source at the version you used. A game without sound can leave the file out.

**5. Rust crates.** MIT and Apache-2.0 ask that their notices travel with copies of the
software: include the crates' licence texts (a single "third-party licences" file is
the usual way; tools such as `cargo-about` or `cargo-license` produce one). Zlib asks
only that a changed source version is marked as changed.

**6. Your assets.** Everything in `assets/` goes on the disc. Make sure it is yours to
distribute.

**7. Names.** "PlayStation" and "PS2" are Sony's trademarks. This project and games
made with it are not affiliated with or endorsed by Sony; do not suggest otherwise, and
do not use Sony's logos.

A minimal notice file for a game could read:

```text
<Game> © <year> <you>.
Built with bevy-ps2 (MIT), Bevy (MIT OR Apache-2.0) and PS2SDK (Academic Free License 2.0).
Contains audsrv (GNU Library GPL 2) and pthread-embedded (GNU Lesser GPL 2.1) from
github.com/ps2dev; the files needed to relink this game against other versions of them
are at <address>. Full licence texts: <address or file>.
Not affiliated with or endorsed by Sony Interactive Entertainment.
```

## Open questions for the maintainers

- The toolchain image is `ps2dev/ps2dev`, named by its digest in `docker/Dockerfile`, so
  the PS2SDK, newlib and pthread-embedded versions in a build are those of that one
  image until the digest is changed on purpose. Release artifacts record it as well (the
  release workflow writes the image ID and the compiler's version into `toolchain.txt`).
  Open: the image itself does not say which commits of PS2SDK and the other libraries
  it was built from in a form this project checks.
- Whether to replace `libaudsrv` with a client written in this project (the RPC protocol
  is small), which would leave no LGPL code statically linked from this side; and
  whether the toolchain's default libraries can be trimmed so that pthread-embedded is
  not linked into programs that use no threads.
- newlib's notices were not gone through file by file.
