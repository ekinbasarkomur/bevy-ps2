# Build settings for the console

`./x ps2 <game> --release --opt=<name>` builds with the compiler setting `<name>.toml`
here, passed to cargo with `--config` over the workspace's `[profile.release]`
(opt-level 2). `--opt=all` builds in each of them in turn. PC and web builds, and debug
builds, do not use these files. What each setting costs and gives, measured on a console:
[docs/build-settings.md](../../docs/build-settings.md).

| Name | What it sets |
|---|---|
| `default` | nothing: the workspace's opt-level 2 (what `./x ps2 --release` builds without `--opt`) |
| `size` | opt-level `"z"` for every crate |
| `size-one-unit` | `size`, and each crate in one code-generation unit |
| `size-fast-frame` | `size`, with the crates a frame runs through (ps2-gs, ps2-rt, glam, bevy_transform, compiler_builtins) and bevy_ps2's functions marked `#[optimize(speed)]` at opt-level 2 |
| `size-fast-engine` | `size-fast-frame`, with the whole of bevy_ps2 at opt-level 2 |

A new setting is a new file here and its name in `SETTINGS` near the top of `./x`.
