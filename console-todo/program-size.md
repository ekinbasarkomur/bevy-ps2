# Program sizes, and what deferring costs

The plugin registers no system for a feature a game does not use; a feature's work is a
*job* put on a list the first time it is used
([docs/performance.md](../docs/performance.md#what-a-game-pays-for-what-it-does-not-use)).
What that did to the sizes, in KiB of RAM (`elf-size`):

| Example | v0.10.1 | Every feature registered (CI) | With jobs (Mac) | 27 December 2026 |
|---|---|---|---|---|
| `hello` | 206 | 206 | 205 | 204 |
| `quads` | 2316 | 2922 | 2349 | 1520 |
| `cubes` | 2315 | 2914 | 2344 | 1493 |
| `sprites` | 2319 | 2916 | 2344 | 1496 |
| `rally` | 2647 | 3099 | 2825 | 1957 |
| `scene` | 2572 | 3055 | 2781 | 1948 |
| `menu` | 2666 | 3563 | 3009 | 2094 |
| `gleamway` | (new) | 4324, over the budget | 3709 | 3230 |

The last column is what the console was sent; other changes made the programs smaller
since. All eight started there. An empty `App::update()` was 264 µs (`ecs-bench`; 297 before),
`dusk` 4.3 ms, `rally` 6.9 ms.

## Measure

- **The plugin's own empty frame**: `quads` with its quads commented out, `update_micros`
  and `collect_micros`. The three job runners (`jobs::run_early`, `run`, `run_late`)
  replaced some twenty systems that did nothing.
- **`rally`** took 6.45 ms in 0.10.0, 6.60 in 0.10.1 and 6.92 now (3D 4.4 ms, the CPU's
  path 0.94). Where the rest went is not known; the whole `Profile` line of frame 450 says
  which part grew.
- **Every build setting with its verdict.** The settings were timed (docs/build-settings.md),
  but that run showed no verdicts. Every setting must print `PS2TEST status=0`:

  ```sh
  PS2_FRAME_LOG=100..400 ./x ps2 rally --release --opt=all --test --features=bevy_ps2/frame-log
  ```

- The size experiment `transform-layout` and each of the four Bevy changes by itself never
  ran on a console.

## By eye and ear

- Lists the renderer draws from are filled in `PostUpdate`. Look at `puppet` and at
  `scene`'s flag (bent meshes): no part a frame late, nothing torn.
- Sound in space is placed before drawing now: listen to `echoes` ([audio2.md](audio2.md)).
