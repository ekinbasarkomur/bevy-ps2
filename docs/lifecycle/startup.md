# Startup systems

A system in `Startup` runs **once**, in the first frame, before any `Update`. It is
where a game sets itself up: loads files, spawns what stays for the whole game, starts
the first level. In Godot this is `_ready` of the main scene.

Part of [How a game runs](README.md). Shown by [`examples/lifecycle`](example.md).

## The smallest one

From `examples/lifecycle/tests/pages.rs`, lines 71-80:

```rust
fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Quad { size: Vec2::splat(64.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
```

`setup` asks for `Commands` and spawns one square. It is never called again.

## Runs when

| Schedule | Runs | Use it for |
|---|---|---|
| `OnEnter(the first state)` | once, **before** the three below (only in a game with [states](states.md)) | The first screen's own things |
| `PreStartup` | once, first | Rarely: what every `Startup` system needs |
| `Startup` | once | **Nearly all setting up** |
| `PostStartup` | once, after `Startup` | Rarely: what needs everything `Startup` spawned |

After `PostStartup` the first frame goes straight on: `First`, `PreUpdate`, `Update` and
the rest run in the same frame ([the whole order](overview.md#what-runs-when)).

## In the example: two systems in order

`examples/lifecycle` sets up in two steps, and says so on the `App`:

```rust
        .add_systems(PreStartup, says("PreStartup"))
        .add_systems(Startup, (load, build).chain())
        .add_systems(PostStartup, ready)
```

From `examples/lifecycle/src/lib.rs`, lines 471-494:

```rust
/// The first `Startup` system: what the others need.
fn load(
    mut commands: Commands,
    mut controllers: ResMut<Controllers>,
    gamepads: Query<&Gamepad>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("Startup: load");
    // The engine has not read a controller yet: there is no `Gamepad` to find.
    facts.gamepads_at_startup = gamepads.iter().count();
    // A resource made with commands is there once the commands are carried out: after
    // this system, before `build`, because the two are chained.
    commands.insert_resource(Palette {
        star: Color(255, 220, 90),
    });
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script());
    }
}

/// The second: it can use what `load` made.
fn build(mut commands: Commands, palette: Res<Palette>, mut log: ResMut<Log>) {
    log.note("Startup: build (has what load made)");
```

Line by line:

- `(load, build).chain()`: two systems in one schedule have **no order** unless you give
  one. `.chain()` says "in the order written". Bevy then also carries out `load`'s
  commands before `build` starts.
- `commands.insert_resource(Palette { .. })`: a command, so the resource is not there
  yet on the next line of `load`. It is there when `build` runs, because of the chain.
- `palette: Res<Palette>` in `build`: asks for the resource. If it were missing, the
  program would stop (see the table below).
- `gamepads: Query<&Gamepad>` in `load` finds **nothing**: the engine makes the
  `Gamepad` entities when it first reads the controllers, in `First`, which comes after
  `Startup`. The example's check: 0 in `Startup`, 1 in the first `Update`.

`ready`, in `PostStartup`, counts the texts `build` spawned and finds them all:
everything `Startup` asked for with commands exists by then.

## What is not there yet

| At `Startup` | Is it there? |
|---|---|
| The screen (`Res<Display>`), `Meshes`, `Scenes`, `Audio`, `Levels` and the other resources of `Ps2Plugin` | Yes: the plugin made them while the app was built. Load pictures, models and sounds here |
| Resources you inserted with `.insert_resource(..)` on the `App` | Yes |
| `Gamepad` entities | **No.** They appear in `First` of the first frame. Do not look for a controller in `Startup`; ask in `Update` |
| A level asked for with `levels.switch_to("Hall")` | **No.** It begins to load in the first `PreUpdate` and arrives some frames later: [Levels in the cycle](levels.md) |
| `Time` | It reads zero: `delta_secs()` is 0 in the whole first frame, `Update` included |
| What another `Startup` system spawns or inserts with commands | Only if you chained the two, and yours is the later one |

And one trap the other way round. In a game with states, **`OnEnter` of the first state
runs before `Startup`**. The example shows it: `OnEnter(Game::Title)` asks for the
resource that `load` makes, as an `Option`, and writes down what it found:

From `examples/lifecycle/src/lib.rs`, lines 550-558:

```rust
/// `OnEnter(Game::Title)`: the title's text, which goes when the title is left.
fn open_title(mut commands: Commands, palette: Option<Res<Palette>>, mut log: ResMut<Log>) {
    log.state("OnEnter(Game::Title)");
    // The first time this runs is before `Startup`: what `Startup` makes is not there.
    log.note(if palette.is_some() {
        "  Startup's resource is there"
    } else {
        "  Startup's resource is NOT there yet"
    });
```

In frame 0 the log says `NOT there yet`; when the game comes back to the title later
(frame 71) it says `is there`. So: **what a state's `OnEnter` needs is made on the
`App`**, with `.insert_resource(..)`, not in `Startup`. The example does that for
everything its state schedules use:

From `examples/lifecycle/src/lib.rs`, lines 328-333:

```rust
        // Resources that state schedules use are made here, not in `Startup`: the first
        // state's `OnEnter` runs before `Startup`.
        .insert_resource(ClearColor(PAPER))
        .insert_resource(Log::new())
        .insert_resource(Facts::default())
        .insert_resource(Score::default())
```

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| `(load, build).chain()` → `(load, build)` | The program stops in the first frame: "Encountered an error in system ...: Parameter ... failed validation: Resource does not exist". Without the chain nothing carries out `load`'s command before `build` runs. (The message does not name the system in this build: Bevy's `debug` feature is off to keep programs small) |
| In `open_title`, ask for `Res<Palette>` instead of `Option<Res<Palette>>` | The same stop, in frame 0, before `Startup` has run at all |
| Move `build` from `Startup` to `Update` | The game runs, and spawns its 59 texts again every frame: 4,662 of them after 80 frames, each drawn. Nothing warns you |
| Look for a `Gamepad` in `load` | It finds none (the example checks this), on every platform, with a controller plugged in or not |

## Common mistakes

- **Two `Startup` systems that depend on each other, without `.chain()`.** It may work
  for months and break when a third system is added: Bevy picks the order.
- **Spawning in `Startup` what belongs to one screen.** It then stays for the whole
  game. Spawn it in the state's `OnEnter` with `DespawnOnExit`:
  [States](states.md#cleaning-up-what-a-state-made).
- **Reading the controller in `Startup`.** There is none yet.
- **Loading a level's files in `Startup` by hand** when the game has several levels:
  let [`Levels`](../levels.md) do it, so they are unloaded again.

## See it in

- [`examples/lifecycle`](example.md): `load`, `build`, `ready`, `open_title`; the
  checks "the first frame" and "Startup found no Gamepad".
- [`examples/pictures`](../../examples/pictures/src/lib.rs): pictures loaded from files
  in `Startup`.
- [`examples/levels`](../../examples/levels/src/lib.rs): a character loaded for the
  whole game in `Startup`, then the first level asked for.
- More on loading: [Assets and file names](../assets.md).
