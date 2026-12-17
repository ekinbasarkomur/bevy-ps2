# bevy-ps2

Write PlayStation 2 games in Rust, with [Bevy](https://bevyengine.org)'s ECS as the goal.
Programs are built on a PC or Raspberry Pi and run on a real PS2.

**Status: early.** Rust programs run on real hardware and draw through the graphics chip.
Bevy itself is not integrated yet. See [docs/ROADMAP.md](docs/ROADMAP.md) and [CHANGELOG.md](CHANGELOG.md).

| Works today (verified on an SCPH-70004) | Not yet |
|---|---|
| `no_std` Rust + `alloc`, linked against PS2SDK | Bevy ECS on the console |
| `println!`, panics, heap, hardware `f32`, atomics | Desktop debug backend |
| 2D drawing: rectangles, shaded triangles | Textures, 3D, VU1, audio |
| Controllers; file access (`host:`, memory card, USB) | |
| Automated tests on the console, exact pixel checks | |

## Quick start

Requirements:

- [rustup](https://rustup.rs) (the pinned nightly installs itself from `rust-toolchain.toml`)
- Docker, with the toolchain image built once: `docker build -t ps2dev-local docker/`
- To run on a console: a PS2 running [ps2link](https://github.com/ps2dev/ps2link) on your network and
  [ps2client](https://github.com/ps2dev/ps2client) on your PATH

```sh
./build triangle                       # → target/ps2/triangle.elf
export PS2HOSTNAME=<console IP>
tools/ps2-test target/ps2/triangle.elf # resets the console, runs it, prints PASS/FAIL
```

The `.elf` also runs from a USB stick with any PS2 launcher (wLaunchELF, OPL's app list).

## Layout

```
crates/ps2-sys     raw declarations of the PS2SDK C functions still in use
crates/ps2-rt      runtime: entry!, println!, heap, panic handler, hardware f32, atomics, files, test protocol
crates/ps2-gs      graphics chip: video mode, drawing packets, 2D primitives, framebuffer readback
crates/ps2-pad     controllers: buttons and analog sticks
examples/hello     smallest program
examples/selftest  25 checks of integers, floats, heap, formatting, atomics
examples/triangle  first picture, with exact pixel checks and a framebuffer checksum
examples/files     write a file over ps2link, read it back
examples/gamepad   move a square with the controller
build              ./build <example>: compile → link → fix up
tools/             link step, instruction fixer, console test runner
docker/            the PS2 toolchain image
ps2-ee.json        description of the PS2's CPU for the Rust compiler
docs/              architecture, roadmap
```

How the pieces fit and how a build works: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Writing a program

Copy `examples/hello`, rename the package in its `Cargo.toml`, then:

```rust
#![no_std]
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("hi");
    ps2_rt::test::finish(0);   // tells tools/ps2-test we passed; omit in a game
}
```

`extern crate alloc;` gives you `Box`, `Vec` and `String`. There is no `std`.

## PS2 rules to remember

- **Floats:** use `f32`. It runs on the hardware FPU, which is not IEEE 754 (no NaN or infinity).
  `f64` works, but in slow software.
- **Atomics:** `core::sync::atomic` does not exist on this target. Use `portable-atomic` with the
  `critical-section` and `fallback` features; `ps2-rt` supplies the critical section.
- **Square root:** `ps2_rt::float::sqrt`.
- **Panics** print to stdout and the TV and make `tools/ps2-test` fail with status 101.

## Acknowledgements

- [ps2-rust](https://github.com/danielnuld/ps2-rust) by Daniel Noé (MIT) showed that current nightly
  Rust can target the PS2 and link against PS2SDK. The target description, the hardware-float
  routines and the float-compare fixup here follow its approach. If you want a Rust PS2 SDK without
  Bevy, look there first.
- [PS2SDK](https://github.com/ps2dev/ps2sdk) and the ps2dev toolchain, which every program here links against.
- [ps2tek](https://psi-rockin.github.io/ps2tek/), the public hardware documentation the graphics code is written from.

## Contributing, versions, licence

- [CONTRIBUTING.md](CONTRIBUTING.md): commit style, testing rules, versioning.
- Licensed under the [MIT licence](LICENSE).
- Third-party credits and the licences of linked PS2SDK code: [NOTICE.md](NOTICE.md).

This project is not affiliated with Sony or the Bevy Foundation. It uses only open-source
tools and public hardware documentation.
