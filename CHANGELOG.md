# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
uses [Semantic Versioning](https://semver.org/). Before 1.0, minor versions may break APIs.

## [Unreleased]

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

[Unreleased]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ekinbasarkomur/bevy-ps2/releases/tag/v0.1.0
