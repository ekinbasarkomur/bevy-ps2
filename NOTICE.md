# Notices

bevy-ps2 itself is licensed under MIT OR Apache-2.0. Programs built with it also contain the
third-party code below.

- **PS2SDK** (https://github.com/ps2dev/ps2sdk), Academic Free License 2.0. Programs built here link
  PS2SDK's startup code and C libraries; `crates/ps2-sys` declares its functions after its headers.
  Copyright the ps2dev contributors. Parts of PS2SDK have other licences (for example `audsrv` is LGPL); check before linking more of it.
- **ps2-rust** (https://github.com/danielnuld/ps2-rust), MIT License, Copyright (c) 2026 Daniel Noé.
  The target description (`ps2-ee.json`), the hardware-float routines in `crates/ps2-rt/src/float.rs`
  and the float-compare fixup in `tools/r5900-fixup.py` follow that project's approach.
