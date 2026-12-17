<!-- Thank you! Please read CONTRIBUTING.md first; the short version is below. -->

## What this changes and why


## How it was tested

<!-- Tick what you actually ran. Leave the rest unticked: an honest "not run" is fine. -->

- [ ] `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets`
- [ ] `tools/matrix pc` (every example's checks on this machine)
- [ ] `tools/matrix web` (the same under Node)
- [ ] `tools/matrix ps2` (every PS2 program builds, fits its size budget, passes the instruction check)
- [ ] On a real PlayStation 2: `./x ps2 <example> --release --test` for: <!-- which examples, which console model, PAL or NTSC -->

## Checklist

- [ ] No existing test was weakened or removed to make this pass.
- [ ] The feature works on PS2, PC and web alike (or the pull request says why not).
- [ ] `CHANGELOG.md` has an entry under `[Unreleased]` if users will notice the change.
- [ ] Docs and example table updated if behaviour or public API changed.
- [ ] Anything not verified on a console is marked as such in the text.
- [ ] Everything added is my own work or its licence and source are stated (no ripped game assets, nothing from leaked SDKs).
