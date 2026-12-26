# Contributing

Thank you for wanting to help. This page is the whole rule book; the
[code of conduct](CODE_OF_CONDUCT.md) applies everywhere.

Good first contributions: trying the examples on a console model or region that has not
been tried (most testing so far is on one PAL slim console), an example for a feature
that has none, a clearer sentence in the docs, a bug report with the exact output.

## Rules

- **Open sources only.** PS2SDK, public hardware documentation (ps2tek), emulator source.
  Nothing from leaked proprietary SDKs, and no assets from existing games. Everything
  added must be your own work or state its licence and source.
- **The console decides.** A feature is done when its test passes on a real PS2.
- **PC and web are never more forgiving.** A feature lands on all three platforms
  together, and the software graphics chip must panic on anything it does not model.
- **Never weaken a test to make it pass.** Do not loosen, skip or delete an existing
  check because it fails: a failing check is information. If a check is itself wrong,
  change it in a commit that says why. A test that fails on the console and passes on
  the PC means the PC side is wrong.
- **Say what you ran.** Do not write "works" or "tested" about something you did not
  run. Anything not verified on a console is marked as such, in the code comments, the
  changelog and the docs.
- **Keep it readable.** Small crates, plain names, a doc comment on every public item
  that says what it is for. Explain hardware terms where they first appear.

## How testing is split

| | Runs | Who |
|---|---|---|
| CI (GitHub Actions) | Formatting, clippy, unit tests; every example's checks on **PC** and in **WebAssembly**, under the console's limits through the software model of the graphics chip; a **build** of every PS2 program with its size and instruction checks | automatically, on every push and pull request |
| A real PlayStation 2 | Every example's checks on the console | **by hand**, by someone with a console connected to the development machine over the network (ps2link + ps2client): `./x ps2 <example> --release --test` |

Tests on the PlayStation 2 itself are not part of CI, and no emulator stands in for
them. If you have no console, say so in the pull request: a maintainer runs the console
tests before the change is released. **A release is only tagged after the console run.**

## Branches

- `main` is what has been released or is about to be: it only takes merges from
  `develop`, after the console run.
- `develop` is where features meet: a feature branch (`feat/...`, `fix/...`) is merged
  into it, and CI runs on every such merge.
- A feature branch on its own runs no CI. Open the pull request into `develop`.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p ps2-softgs -p ps2-image -p ps2-audio -p ps2-rt -p bevy_ps2 -- --test-threads=1
tools/matrix pc                    # every example's checks on this machine
tools/matrix web                   # the same under Node
tools/matrix ps2                   # every PS2 program builds (needs Docker)
python3 tools/check-docs.py        # no dead links; every type, example, feature and property has its page
```

and, if you have a console:

```sh
export PS2HOSTNAME=<console address>
./x ps2 <example> --release --test         # the examples your change touches, at least
for e in $(tools/matrix ps2 --list); do ./x ps2 "$e" --release --test || echo "FAILED: $e"; done
```

`tools/matrix <pc|web|ps2> [names…]` runs one platform's column for every example (or
the ones named) and prints a table. More in [docs/testing.md](docs/testing.md).

## PS2 pitfalls

- DMA data must be 16-byte aligned and written back from the cache before the transfer.
- Hardware registers are read and written with volatile access (`ps2_gs::regs::Reg`).
- `f32` only in hot code; no `f64`.
- `core::sync::atomic` only has `load` and `store` here; for anything else use
  `portable-atomic`.
- A loop that never sleeps starves the network link. Wait with `Screen::wait_vsync()`.

## Adding an example

An example is a small program that shows one thing and checks itself.

1. Copy the nearest existing one: `examples/<name>/` with `Cargo.toml`, `src/lib.rs`
   (the program) and `src/main.rs` (three lines that start it on a PC). The package
   name is the folder's name; keep `publish = false` and a one-line `description`.
2. Start `src/lib.rs` with a comment that says what the example shows, how its files
   are laid out if it has any, and the controls on a console and in a browser.
3. Give it checks through `ps2_rt::test::Checks`, at a fixed frame, that pass without a
   controller (the PC build and the test runners have none): see
   [docs/testing.md](docs/testing.md#writing-checks). `t.report()` lets it carry on as a
   demo afterwards.
4. Art follows [the Blender layout](docs/BLENDER.md): sources in `art/`, exports in
   `assets/` by collection prefix, both committed. Generated pictures and sounds come
   with the script that makes them (`make-*.py`), so their origin is plain.
5. Keep a frame's work modest (the budget is 20 ms on a 294 MHz CPU), and say in the
   header and the changelog whether it has been run on a console.
6. Add a row to the README's example table and the example's own page,
   `docs/examples/<name>.md`: `python3 tools/doc-page.py example <name>` writes it from
   the header and the checks, and you fill in what it marks `TODO`
   ([Short pages](#short-pages-examples-features-properties); `tools/check-docs.py`
   fails without the two). Add the example to the "Example program" of the feature's
   page in `docs/features/`, a section or an example in the guide of its feature, an
   entry under `[Unreleased]` in `CHANGELOG.md`, and, if it cannot run on some platform,
   a line with the reason in the skip list at the top of `tools/matrix`.
7. Run `./x pc <name> --test`, `./x web <name> --test`, `./x ps2 <name> --release`.

## Commits

[Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`.
Types: `feat`, `fix`, `perf`, `docs`, `test`, `build`, `ci`, `refactor`, `chore`. Scope
is the crate or area (`ps2-gs`, `bevy_ps2`, `examples`, `tools`). One logical change per
commit, and it must build. Write the summary for someone reading the log a year from
now; put measurements (before and after, on what) in the body.

## Docs

The guides are plain Markdown in `docs/` ([index](docs/README.md)). When behaviour or
public API changes, change the page that describes it in the same pull request; a new
public type in `bevy_ps2` needs a section in `docs/reference.md`
(`tools/check-docs.py` fails without it). Numbers quoted anywhere must match
`CHANGELOG.md`, which is where measurements are recorded.

Everything is documented, old and new. The check enforces the parts it can:

| What | Where it must be |
|---|---|
| A public type of `bevy_ps2` | A heading in `docs/reference.md`, with its fields or methods, a short example and a `Guide:` link; a `///` comment on the item and on each public field and method |
| An example | A row in the README's tables and its page `docs/examples/<name>.md` |
| A feature | A row in the README's Features table that links to its page `docs/features/<name>.md`, which names its example program |
| A custom property or a name the converter or the loader reads from Blender | Its page `docs/properties/<Name>.md`, which says which example shows it, and a row of the table in [docs/BLENDER.md](docs/BLENDER.md#every-property-and-name-in-one-table) |
| A cargo feature, an environment variable, an option of `./x` or of a tool, a key of `[package.metadata.ps2]` | [docs/settings.md](docs/settings.md) |
| A message a game reads | The table in [docs/reference.md](docs/reference.md#messages) |
| A new page | A row in a table of [docs/README.md](docs/README.md), so the site puts it in a category (`python3 tools/gallery.py --docs --self-test`) |

### Short pages: examples, features, properties

The book prefers many short pages in categories to a few long ones. Three folders hold
one short page per thing, each kind with the same sub-sections, and the pages link to
each other: a feature names its example program and its Blender properties, a property
says which example shows it, an example lists the features and properties it uses.

| Folder | One page per | Start one with |
|---|---|---|
| `docs/examples/` | example program in `examples/` | `python3 tools/doc-page.py example <name> --category="Collision and movement"` |
| `docs/features/` | feature of the engine, as a user would look it up by name | `python3 tools/doc-page.py feature <name> --title="Fog by distance" --category="Lighting and effects"` |
| `docs/properties/` | Blender custom property or naming convention | `python3 tools/doc-page.py property <Name> --category="Level and spawning"` |

The command writes the page with what it can read from the repository (an example's
description, controls, checks, engine types and files; where a property is read; which
examples name a feature) and leaves a `TODO` wherever you must write. It then runs
`python3 tools/doc-page.py index`, which puts the page in its category's table of the
folder's index (`docs/<folder>/README.md`) and writes where things are used: the table
"Used in" of every feature's and property's page (every example that uses it, with file
and line, found by looking through the examples for the words the section's first
sentence names) and the table "Uses" of every example's page (the reverse). Run `index`
again whenever you change an example's code, a page's first sentence, its `Category:`
line or the words it looks for; do not edit those tables or the indexes' rows by hand
(the rows' order is yours to change).

Code in these pages is quoted from the examples, never made up, under a line that says
where it is from: ``From `examples/mist/src/lib.rs`, lines 160-166:`` right above the
code block. `tools/check-docs.py` fails when the block is no longer in that file (every
line of it, in order; `// ...` marks lines left out); `python3 tools/doc-page.py quotes`
writes the line numbers again when the code has only moved. A category that does not exist
yet is made by naming it.

Keep a page short (40 to 80 lines): it sums up and links to the guide's section and the
reference's entries, it does not repeat them. `tools/check-docs.py` fails if a page is
missing, lacks a sub-section, still has a `TODO`, names no example (and does not say
"None yet." or "No example shows this yet."), or if an index is out of step.

A guide's section on a feature has a small example, what it costs, and "not run on a
console" where that is true.

**Pictures.** A picture goes in `docs/images/<page>/`, as a PNG of about 200 KB at
most, with alt text that says what is in it and a caption in italics under it. No
names of people and no paths of a home folder may be visible in one. The pictures of
Blender are made by a script, so that they can be made again when Blender or the
conventions change: `tools/doc-shots/run.sh` opens Blender for half a minute on a small
scene it builds in memory, with a settings folder of its own, and writes
`docs/images/blender/`. The pictures in `docs/images/examples/` are each example's
thumbnail from the gallery: `./x gallery`, then `python3 tools/doc-shots/examples.py`.

## Versions and releases

All crates share one version (`[workspace.package]` in `Cargo.toml`), following SemVer;
before 1.0, minor versions may break APIs. The crates are not published on crates.io.

To release:

1. Run every example's test **on a real PlayStation 2** (the loop above) and fix or
   record what fails. This step is not optional and cannot be delegated to CI.
2. Move the `[Unreleased]` entries in `CHANGELOG.md` under the new version and date,
   update the comparison links at its end, and bump the workspace version.
3. Commit as `chore(release): vX.Y.Z` and tag `vX.Y.Z`.
4. Pushing the tag starts `.github/workflows/release.yml`, which builds the PS2
   programs, disc images and web builds and opens a **draft** release with them. Read
   it through, then publish.

## Licence

By contributing you agree that your contribution is under the project's
[MIT licence](LICENSE). If you add a dependency or link another library, add it to
[THIRD_PARTY.md](THIRD_PARTY.md) with its licence.
