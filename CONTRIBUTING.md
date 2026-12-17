# Contributing

## Rules

- **Open sources only.** PS2SDK, public hardware documentation (ps2tek), emulator source.
  Nothing from leaked proprietary SDKs.
- **The console decides.** A feature is done when its test passes on a real PS2.
  Never change a test to make it pass.
- **Keep it readable.** Small crates, plain names, a doc comment on every public item that
  says what it is for. Explain hardware terms where they first appear.

## PS2 pitfalls

- DMA data must be 16-byte aligned and written back from the cache before the transfer.
- Hardware registers are read and written with volatile access (`ps2_gs::regs::Reg`).
- `f32` only in hot code; no `f64`.
- No `core::sync::atomic`; use `portable-atomic`.

## Commits

[Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`.
Types: `feat`, `fix`, `docs`, `test`, `build`, `refactor`, `chore`. Scope is the crate or area
(`ps2-gs`, `examples`, `tools`). One logical change per commit, and it must build.

## Versions and releases

All crates share one version (`[workspace.package]` in `Cargo.toml`), following SemVer.
To release: move the `[Unreleased]` entries in `CHANGELOG.md` under the new version and date,
bump the workspace version, commit as `chore(release): vX.Y.Z`, and tag `vX.Y.Z`.

## Before you commit

```sh
cargo fmt --all
./build hello && ./build selftest && ./build triangle
tools/ps2-test target/ps2/selftest.elf     # if you have a console
```
