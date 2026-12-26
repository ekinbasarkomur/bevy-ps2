# A game in its own repository

A game does not have to live in the engine's `games/` folder. It can be a folder of its
own anywhere on your disk, with its own git repository, its own `Cargo.lock` and its
own `target/`, and still be built, run and tested on all three platforms. The engine is
then a checkout of bevy-ps2 somewhere else, and nothing in that checkout is written to.

## Creating one

Give `./x new` a path instead of a bare name (a path has a `/` in it):

```sh
~/src/bevy-ps2/x new ~/games/mygame      # the last part is the game's name: 8 characters at most
cd ~/games/mygame
git init
```

You get the same starter as `./x new mygame` makes in `games/`, plus what a repository
of its own needs:

```text
mygame/
  art/  assets/  src/    the starter: a level from Blender to walk around in
  Cargo.toml             a package of its own, naming the engine by its git tag
  x                      a small script that hands over to the engine's ./x
  README.md              how to build it, and which engine version it was made with
  .gitignore             target/ and what a run leaves behind
```

## Working on it

From the game's folder, the game's `./x` takes the same words as the engine's, without
the game's name:

```sh
export BEVY_PS2_HOME=~/src/bevy-ps2      # where the engine is; see below
./x web --run                            # http://localhost:8000/?game=mygame
./x pc --test
./x ps2 --release --iso                  # on a machine with Docker
./x ps2 --release --opt=all              # in every build setting (docs/build-settings.md)
```

Or from anywhere, with the engine's `./x` and the game's path:

```sh
~/src/bevy-ps2/x web ~/games/mygame --run
~/src/bevy-ps2/x pc . --test             # "." is the folder you are in
```

A name without a `/` still means a game in the engine's `games/` or `examples/`.

Everything is built into the game's own `target/`:

| What | Where |
|---|---|
| The PC program | `target/<debug|release>/<game>`; `--run` starts it in `target/pc/<profile>/<game>/` |
| The web build | `target/web/<profile>/` |
| The PS2 program and disc image | `target/ps2/<profile>/<game>.elf`, `<game>.iso` |
| The prepared assets | `target/assets/<game>/` |

The disc ID of `--iso` comes from the game's own `Cargo.toml`, as for any game:

```toml
[package.metadata.ps2]
id = "SLUS_990.42"
```

The same heading takes `ram_mb = 64` and `vram_mb = 8`: more memory than a PS2 has, for
experiments on a PC and the web ([Three platforms](PLATFORMS.md#a-games-own-sizes)), and
`test_frames = 6000`: how many frames the web test waits for a self-test longer than the
usual 3000 ([Testing](testing.md#a-longer-self-test-on-the-web)).

## How the game finds the engine

The game's `Cargo.toml` says which version of the engine it was made for, in the way
cargo spells it:

```toml
[dependencies]
ps2-rt = { git = "https://github.com/ekinbasarkomur/bevy-ps2", tag = "v0.12.0" }
bevy_ps2 = { git = "https://github.com/ekinbasarkomur/bevy-ps2", tag = "v0.12.0" }
```

A game needs more from the engine than its crates: the description of the PS2's CPU
(`ps2-ee.json`), the flags that build Rust's `core` and `alloc` for it, the pinned Rust
toolchain, the link step (`tools/link.mk`), the web page, and the asset tools, which
must agree with the crates about the file formats. So a build always uses **one
checkout of the engine for all of it**: the checkout whose `./x` runs. Its crates are
used in place of the git repository named above, and its tools do the rest. There are
two ways to say which checkout that is.

**By path**, for working on the game and the engine together. Either call the engine's
`./x` with the game's path, or set `BEVY_PS2_HOME` and use the game's `./x`:

```sh
BEVY_PS2_HOME=~/src/bevy-ps2 ./x pc --test
```

A change in the engine's crates is picked up by the game's next build. The checkout may
be newer than the tag in `Cargo.toml` (a line says so); if it is older, the build stops.

**By tag**, for a machine with no checkout of the engine. Without `BEVY_PS2_HOME`, the
game's `./x` reads the tag from the `bevy_ps2` line and fetches that version of the
engine once, into `~/.cache/bevy-ps2/<tag>/` (or `$XDG_CACHE_HOME/bevy-ps2/<tag>/`):

```sh
git clone <your game's repository> && cd mygame
./x pc --test                            # fetches bevy-ps2 at the tag, then builds
```

This needs an engine version that knows about games outside its folder: 0.11.0 or
later. With an older tag such as `v0.10.1` the script says so and asks for `BEVY_PS2_HOME`.

What the build takes from where:

| | From |
|---|---|
| `bevy_ps2`, `ps2-rt` and the other engine crates, the VU programs inside them | the engine checkout (`crates/`) |
| The Rust toolchain (a pinned nightly) | the engine's `rust-toolchain.toml` |
| `ps2-ee.json`, the `build-std` flags, the build profiles, `tools/link.mk`, the instruction and size checks | the engine checkout |
| The web page and its JavaScript | the engine's `web/` |
| The asset tools, the test runners, the disc builder | the engine's `tools/` |
| The engine's fixed copies of a few Bevy crates (`patches/`, each with a `PATCH.md`) | the engine checkout |
| Bevy and the other crates from crates.io, at the versions in the game's `Cargo.lock` | crates.io |
| The code, `assets/`, `art/`, the disc ID | the game's folder |

The game's repository holds no copy of the engine's tools.

### The Rust toolchain

`./x` runs cargo from the engine's folder, so rustup uses the nightly pinned in the
engine's `rust-toolchain.toml`, and fetches it by itself. The game needs no
`rust-toolchain.toml`, and one it has is not used by `./x`. A newer engine brings its
own toolchain with it.

### The build profiles

Optimisation levels and `panic = "abort"` are the engine's (the `[profile.*]` sections
of its `Cargo.toml`): `./x` hands them to cargo, so that a game outside the repository
is built exactly like one inside. `[profile.*]` sections in the game's `Cargo.toml` do
not change them.

### Cargo on its own, and editors

`./x` passes cargo a small settings file it writes to `target/bevy-ps2.toml`: it says
"take the engine's crates from this checkout", names the engine's patched Bevy crates
(cargo does not pass a dependency's `[patch]` on to the game that uses it) and carries
the profiles. Plain `cargo
check` in the game's folder, or an editor's rust-analyzer, does not know that file and
takes the engine from the git tag and Bevy's crates unpatched instead, which may not
compile (an unpatched Bevy crate can fail where the engine needs its fix) and rewrites `Cargo.lock` to
name the git commit; the next `./x` writes it back. To make plain cargo agree with
`./x`, link the file as the folder's cargo settings, once:

```sh
mkdir -p .cargo && ln -s ../target/bevy-ps2.toml .cargo/config.toml
```

(and add `/.cargo/config.toml` to `.gitignore`: it holds a path on your machine).

The first build of a game asks GitHub for the tag even when the crates then come from
a checkout: cargo wants to see the repository a dependency names. The tag must exist.

## Upgrading the engine

1. Get the newer engine: `git pull` (or `git checkout v0.11.0`) in your checkout. With
   the by-tag way there is nothing to do here.
2. Change the tag on the `ps2-rt` and `bevy_ps2` lines of the game's `Cargo.toml` (and
   on any other engine crate it names).
3. Build. Read the engine's [changelog](../CHANGELOG.md) for what changed: before 1.0 a
   minor version may break APIs. The toolchain, the tools and the profiles follow by
   themselves.

Bevy and the other crates stay at the versions in the game's `Cargo.lock` until you run
`cargo update` there.

## What is in the game's repository, and what is not

Commit: `src/`, `assets/`, `art/`, `Cargo.toml`, `Cargo.lock`, `x`, `README.md`,
`.gitignore`.

Not there, and not needed: the engine's crates and tools, `ps2-ee.json`, the web page,
`rust-toolchain.toml`. `target/` is ignored.

An existing game from `games/` moves out by moving its folder and changing the lines
of its `Cargo.toml` that end in `.workspace = true`: `edition = "2024"`, a `version`,
the engine crates by `git` and `tag` as above, and an empty `[workspace]` table at the
end. Copy `x` and `.gitignore` from a game made with `./x new <path>` (the script reads
the game's name from `Cargo.toml`).

## On the machine with Docker and the console

The console build is the same there:

```sh
docker build -t ps2dev-local ~/src/bevy-ps2/docker/     # once
export BEVY_PS2_HOME=~/src/bevy-ps2
export PS2HOSTNAME=192.168.1.50
./x ps2 --release --test
./x ps2 --release --iso
```

For the link step the toolchain's container is given two folders: the engine's
checkout, read-only, and the game's `target/`, which is the only place it writes to.
`ps2client` serves the game's files from `target/ps2/<profile>/`, where `./x` puts the
prepared assets and `audsrv.irx`.

## Messages

| Message | Cause and cure |
|---|---|
| `… is not a game: there is no such folder` | The path given to `./x` does not exist |
| `… is not a game: a game is a folder with a Cargo.toml and src/` | The path is a folder, but not a game's. `./x new <path>` makes one |
| `engine not found: …` | The game's `./x` has no engine: `BEVY_PS2_HOME` names a folder without bevy-ps2 in it, or the tag in `Cargo.toml` could not be fetched. Set `BEVY_PS2_HOME` to a checkout |
| `the bevy-ps2 at … is too old to build a game outside its own folder` | The engine the game's `./x` found is 0.10.1 or older. Set `BEVY_PS2_HOME` to a newer checkout |
| `this engine (…) is version X, older than the Y that … asks for` | The game's `Cargo.toml` names a newer tag than the checkout in use. Update the checkout, or point `BEVY_PS2_HOME` at a newer one |
| `note: … asks for bevy-ps2 X and is built with Y` | Not an error: the checkout in use is newer than the tag. Change the tag when the game is meant for the newer engine |
| `the Docker image ps2dev-local with the PS2 toolchain is missing` | Build it once: `docker build -t ps2dev-local <engine>/docker/` |
