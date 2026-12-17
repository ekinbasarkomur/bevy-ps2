# Roadmap

Each milestone ends with a test that passes on a real PS2.

| Milestone | Goal | Status |
|---|---|---|
| M0 | Console test runner; framebuffer readback and checksum | Done (0.1.0) |
| M1 | Rust `no_std` hello over ps2link | Done (0.1.0) |
| M2 | Heap, atomics, integer and float correctness | Done (0.1.0) |
| M3 | 2D drawing from Rust with exact pixel checks | Done (0.1.0) |
| M4 | Pad input; file access | Done (0.2.0) |
| M5 | Empty Bevy `App` on the console; measure frame cost and memory | Next |
| M6 | Desktop debug backend: the same packets drawn by a software GS on a PC | |
| M7 | Textures, depth buffer, double buffering | |
| M8 | 3D with VU1 | |
| M9 | Audio | |

## Open items

- Differential tests against the C PS2SDK samples (same picture, same checksum).
- Replace remaining C pieces with Rust (see ARCHITECTURE.md, "What is still C").
- CI that builds every example.
- Drop `tools/r5900-fixup.py` once Rust ships an LLVM with the R5900 float-compare fixes.
- Frame cost and memory of Bevy's ECS on the console are unmeasured.
