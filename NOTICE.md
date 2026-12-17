# Notices

bevy-ps2 is licensed under the MIT licence ([LICENSE](LICENSE)).
Copyright (c) 2026 bevy-ps2 contributors.

Programs built with it also contain, or are distributed together with, third-party
software. The full list, with licences, where each piece ends up, and what to ship or
mention when you release a game, is in **[THIRD_PARTY.md](THIRD_PARTY.md)**. In short:

- **PS2SDK** (<https://github.com/ps2dev/ps2sdk>), Academic Free License 2.0, Copyright
  the ps2dev contributors. Every PS2 program built here links PS2SDK's start-up code and
  C libraries; `crates/ps2-sys` declares its functions after its headers.
- **audsrv** (part of PS2SDK), GNU Library General Public License 2. Games that use sound
  (every game built on `Ps2Plugin`) link PS2SDK's small client library for it and load
  the driver `audsrv.irx` at run time, as a separate file taken unchanged from PS2SDK.
  Source: PS2SDK, `iop/sound/audsrv` and `ee/rpc/audsrv`.
- **pthread-embedded** (<https://github.com/ps2dev/pthread-embedded>), GNU Lesser General
  Public License 2.1. Linked into every PS2 program through the toolchain's default
  libraries.
- **newlib** (the C library, permissive licences) and **libgcc** (GPL 3 or later with the
  GCC Runtime Library Exception), from the ps2dev toolchain.
- **The Rust core and alloc libraries**, and **Bevy** (<https://bevyengine.org>) with its
  dependencies from crates.io: MIT OR Apache-2.0 for nearly all, Zlib and MIT for a few.
- **ps2-rust** (<https://github.com/danielnuld/ps2-rust>), MIT License, Copyright (c) 2026
  Daniel Noé. The target description (`ps2-ee.json`), the hardware-float routines in
  `crates/ps2-rt/src/float.rs` and the float-compare fix-up in `tools/r5900-fixup.py`
  follow that project's approach.

This project is not affiliated with or endorsed by Sony Interactive Entertainment or the
Bevy Foundation. "PlayStation" and "PS2" are trademarks of Sony Interactive Entertainment.
