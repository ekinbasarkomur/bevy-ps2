# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
uses [Semantic Versioning](https://semver.org/). Before 1.0, minor versions may break APIs.

## [Unreleased]

## [0.2.0] - 2026-12-17

### Added
- `ps2-pad`: controller support (buttons, analog sticks) through the console's pad drivers.
- `ps2_rt::fs`: read and write whole files on `host:`, `mc0:`, `mass:`, `rom0:` and other devices.
- `ps2_rt::test::Checks::report`: report a test result and keep the program running.
- `ps2-sys`: declarations for file access, IOP module loading and libpad.
- Examples: `files` (6 checks) and `gamepad` (4 checks, then an interactive demo).

### Changed
- `Screen::wait_vsync` sleeps on a semaphore signalled by the vertical-blank interrupt instead of
  polling a register.
- Licence is now MIT only (was MIT OR Apache-2.0).

### Fixed
- A program that drew every frame without sleeping starved ps2link, so the console could no
  longer be reset over the network.

## [0.1.0] - 2026-12-17

First version. Everything below was verified on a real PS2 (SCPH-70004, PAL).

### Added
- Rust target description for the PS2's CPU (`ps2-ee.json`) and a pinned nightly toolchain.
- `./build`: compile with cargo, link with the PS2 GCC against PS2SDK, fix up and check instructions.
- `tools/r5900-fixup.py`: rewrites unsupported float compares; rejects instructions the CPU lacks.
- `tools/ps2-test`: runs a program on the console and returns its pass/fail status.
- `ps2-sys`: declarations of the PS2SDK C functions in use.
- `ps2-rt`: `entry!`, `print!`/`println!`, global allocator, panic handler, hardware `f32`
  arithmetic, critical section for `portable-atomic`, test protocol.
- `ps2-gs`: video mode setup (PAL/NTSC), GIF packets over DMA, rectangles, shaded triangles,
  vertical sync wait, framebuffer readback with CRC-32.
- Examples: `hello`, `selftest` (25 checks), `triangle` (5 pixel checks).

[Unreleased]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ekinbasarkomur/bevy-ps2/releases/tag/v0.1.0
