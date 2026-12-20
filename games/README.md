# Your games

`./x new <name>` creates a game here: `art/` (Blender files), `assets/` (what they
export) and `src/`, with a small level to walk around in. Build and run it like any example:

    ./x web <name> --run                  in a browser
    ./x pc <name> --test                  its own checks, once it has some
    ./x ps2 <name> --release --run        on the console
    ./x ps2 <name> --release --iso        a disc image for a loader such as OPL

Where to go from there:

- [Your first game](../docs/first-game.md) turns the starter into a small game, step by step.
- [From Blender to the PS2](../docs/BLENDER.md): what carries over from Blender, and how.
- [Reference](../docs/reference.md): every component and resource.

Everything in this folder except this file is ignored by git (see `.gitignore`): a game
is yours, and usually lives in a repository of its own. Creating one adds it to the
workspace's `Cargo.lock`; do not commit that change to the engine's repository.

A game does not have to be here at all: `./x new ~/games/mygame` (a path instead of a
name) creates one in a folder of its own, with its own `Cargo.lock` and `target/`, and
leaves this repository untouched. See
[A game in its own repository](../docs/own-repository.md).
