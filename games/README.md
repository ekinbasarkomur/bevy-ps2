# Your games

`./x new <name>` creates a game here from the starter in `tools/template/`: it loads
`assets/level.glb` (replace it with your own export from Blender) and lets you walk around
in it. Build and run it like any example:

    ./x web <name> --run                  in a browser
    ./x ps2 <name> --release --run        on the console
    ./x ps2 <name> --release --iso        a disc image for a loader such as OPL

See [docs/BLENDER.md](../docs/BLENDER.md) for what carries over from Blender.
