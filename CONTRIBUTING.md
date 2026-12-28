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
- **Mechanisms in the engine, rules in the game.** `crates/bevy_ps2` holds only what
  every game uses: who was touched, how far, in which frame; movement against the
  level; input; sight; levels; drawing; and the messages that report them. What those
  *mean* (health, dying, teams, resistance, a push, a score, a pick-up) is a rule, and
  does not go in. Two questions decide: **does every game use it, and could a game do
  it by reading a message?** If not every game uses it, or a message is enough, it is
  a rule. A rule that games share goes to the library beside the engine,
  `crates/rules`: one file, one component, one plugin, nothing that a game's own code
  could not use, an entry in [docs/rules-reference.md](docs/rules-reference.md) and a
  place in [docs/rules.md](docs/rules.md). When a rule cannot be written because the
  engine does not tell enough, add the smallest general thing that tells it (a field
  in a message, a question asked of the game, like `HitGate`), never the rule.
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
cargo test -p ps2-softgs -p ps2-image -p ps2-audio -p ps2-rt -p bevy_ps2 -p rules -- --test-threads=1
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
6. Add a row to the README's example table and the example's section in the chapter of
   its topic: `python3 tools/doc-page.py example <name> --chapter=docs/<chapter>.md`
   writes it from the header and the checks, and you fill in what it marks `TODO`
   ([Chapters](#chapters-where-examples-features-and-properties-are-explained);
   `tools/check-docs.py` fails without the two). Add an entry under `[Unreleased]` in
   `CHANGELOG.md`, and, if it cannot run on some platform, a line with the reason in the
   skip list at the top of `tools/matrix`.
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
| An example | A row in the README's tables, a row in [docs/examples/README.md](docs/examples/README.md), and its section in the chapter of its topic (a larger game: its page `docs/examples/<name>.md`) |
| A feature | A row in the README's Features table that links to its section in a chapter, and a row in [docs/features.md](docs/features.md) |
| A custom property or a name the converter or the loader reads from Blender | Its section in the chapter of its topic, which says which examples use it; a row in [docs/properties.md](docs/properties.md) and in the table of [the Blender guide](docs/blender/in-the-game.md#every-property-and-name-in-one-table) |
| A component, message or set of the rules library (`crates/rules`) | A heading in [docs/rules-reference.md](docs/rules-reference.md). A Blender property of the library: its section in the [rules chapter](docs/rules.md), a row in [docs/properties.md](docs/properties.md) and in the table of [the Blender guide](docs/blender/in-the-game.md#rules-of-the-game-from-the-library) |
| A cargo feature, an environment variable, an option of `./x` or of a tool, a key of `[package.metadata.ps2]` | [docs/settings.md](docs/settings.md) |
| A message a game reads | The table in [docs/reference.md](docs/reference.md#messages) |
| A new page | A row in a table of [docs/README.md](docs/README.md), so the site puts it in a category (`python3 tools/gallery.py --docs --self-test`) |

### Chapters: where examples, features and properties are explained

The book is chapters by topic (`docs/<topic>.md`). A chapter explains a topic whole: what
it is, the smallest code, the Blender side, each Blender property of the topic, the
examples that show it with a tour of their code, what happens when you change something,
common mistakes, costs. There is no page per feature or per property. A chapter that
grows past about 900 lines is cut at its `##` headings into a head page and a few
sub-pages in a folder of the same name (`docs/collision.md` and `docs/collision/sweeps.md`):
real units of the topic, never one page per feature. Each new page gets a row in
[docs/README.md](docs/README.md) right under its head page's row, which is how the site
nests it.

- **An example** has a section in the chapter of its topic, under a heading
  ``The `<name>` example``, with these sub-sections one level down: *Run it*, *A tour of
  the source*, *What it checks*, *Ideas to change*, *Uses*. Start it with
  `python3 tools/doc-page.py example <name> --chapter=docs/<chapter>.md` and fill in what
  it marks `TODO`. A whole small game has a page of its own instead
  (`--page`: `docs/examples/<name>.md`).
- **A Blender property** has a section under a heading ``The `<Name>` property`` with
  *Value and default*, *The same from code*, *What the converter and the loader do*, *Try
  changing* and *Used in*: `python3 tools/doc-page.py property <Name> --chapter=docs/<chapter>.md`.
- **A feature** is a section of a chapter with a *Try changing* and a *Used in* under it:
  `python3 tools/doc-page.py feature "<Title>" --chapter=docs/<chapter>.md`.

Three tables at the end of the book list everything with a link to its section:
[Examples](docs/examples/README.md), [All features](docs/features.md) and
[All properties](docs/properties.md). `python3 tools/doc-page.py index` keeps them in
step (a new section's row arrives under "Not sorted yet": move it to its category; the
"Shown by" column of the properties table is written from each property's *Used in*) and
writes two things by looking through every example's code and assets:

- under every *Used in*: the table of every example that uses the feature or property,
  with file and line. The sentence above the table names the words looked for
  ("Every example in which `Fog` or `NoFog` is found ..."): change the words there. The
  third column ("What it does there") and the text under the table are yours.
- under every example's *Uses*: the table of every feature and property found in it.

**Code in the book is quoted from the examples, never made up.** Write a line
``From `examples/mist/src/lib.rs`, lines 160-166:`` above the code block (line numbers
are optional). `tools/check-docs.py` fails when the block is no longer in that file;
`python3 tools/doc-page.py quotes` writes the line numbers again after the code moved.

**A row of a "Try changing" table must be true**: make the change and run the example on
a PC, or read it from the code and name the function that decides.

When a section's heading changes, its links change: `tools/check-docs.py` names every
dead one. A page that was folded into a chapter keeps its old address on the site
through `tools/doc-moves.tsv` (old page, where it went); keep the second column right.

`tools/check-docs.py` fails when an example or a property has no section, when a
sub-section is missing, when a `TODO` is left, when quoted code is gone, or when a
table is out of step.

## Versions and releases

All crates share one version (`[workspace.package]` in `Cargo.toml`), following SemVer;
before 1.0, minor versions may break APIs. The crates are not published on crates.io.

To release:

1. Run every example's test **on a real PlayStation 2** (the loop above) and fix or
   record what fails. This step is not optional and cannot be delegated to CI.
2. Move the `[Unreleased]` entries in `CHANGELOG.md` under the new version and date,
   update the comparison links at its end, and bump the workspace version.
3. Record how large the programs of this version are. Download the ones CI built for the
   commit you release from (`gh run download <run> --name ps2-programs --dir <folder>`,
   into an empty folder), then:

   ```sh
   python3 tools/size-history.py add X.Y.Z <folder>
   python3 tools/size-history.py write
   ```

   Read the new column of [docs/program-sizes.md](docs/program-sizes.md) and add a few
   lines there on what grew and why.
4. Commit as `chore(release): vX.Y.Z` and tag `vX.Y.Z`.
5. Pushing the tag starts `.github/workflows/release.yml`, which builds the PS2
   programs, disc images and web builds and opens a **draft** release with them. Read
   it through, then publish.

## Licence

By contributing you agree that your contribution is under the project's
[MIT licence](LICENSE). If you add a dependency or link another library, add it to
[THIRD_PARTY.md](THIRD_PARTY.md) with its licence.
