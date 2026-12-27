# Commands, and when changes apply

"I spawned an entity. Why does my query not find it?" Because `commands.spawn(..)` does
not spawn. It **writes down a wish**, and Bevy carries the wishes out a moment later, at
a known point. In Godot the nearest thing is `call_deferred` and `queue_free`.

Part of [How a game runs](README.md). Shown by `examples/lifecycle`.

## The smallest one

```rust
fn spawn_coin(mut commands: Commands, coins: Query<(), With<Coin>>) {
    let before = coins.iter().count();
    commands.spawn((Coin, Transform::IDENTITY));
    // Still `before`: the coin does not exist yet.
    assert_eq!(coins.iter().count(), before);
}
```

What goes through `Commands`: spawning and despawning entities, adding and removing
components, inserting and removing resources, triggering an observer's event. What does
**not**: changing a value that is already there. `transform.translation.x += 1.0`
through a `Query<&mut Transform>`, or `score.0 += 1` through a `ResMut<Score>`, happens
at once, on that line.

## When are they carried out?

| Where the command was given | It has happened by |
|---|---|
| In a system | **Never inside the same system** |
| In system `a`, with `b` ordered after it (`.chain()`, `.before`, `.after`, or sets in order) | The start of `b`, in the same frame |
| In a system with no order to the one that looks | The end of the schedule at the latest: so the next schedule, or the next frame |
| In `Startup` | `PostStartup`, and the whole first frame |
| In `OnEnter(..)` | The same frame's `FixedUpdate` and `Update` |
| In `Update` | `PostUpdate`: the engine's jobs and the drawing of this frame |

So an entity spawned in `Update` or in a state's `OnEnter` **is drawn in the frame it
was asked for**. The example checks it: the square spawned by `OnEnter(Game::Playing)`
in frame 11 is counted as drawn in frame 11.

## In the example

```rust
/// `Order::Input`: ✕ catches a star.
fn press(
    gamepads: Query<&Gamepad>,
    stars: Query<(), With<Star>>,
    palette: Res<Palette>,
    mut commands: Commands,
    mut caught: MessageWriter<Caught>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("Input: press");
    if !pressed(&gamepads, GamepadButton::South) {
        return;
    }
    let had = stars.iter().count();
    caught.write(Caught);
    // A command: carried out later, when this system has returned.
    commands.spawn((
        Star,
        DespawnOnExit(Game::Playing),
        Quad {
            size: Vec2::splat(14.0),
            color: palette.star,
        },
        Collider::sphere(7.0),
        Transform::from_xyz(240.0 + 20.0 * had as f32, 196.0, 0.0),
    ));
    log.note("  writes Caught, asks for a Star");
    // So this system's own query does not find the star it has just asked for.
    facts.counted_by_press.push(stars.iter().count());
}
```

Line by line:

- `stars: Query<(), With<Star>>` counts the stars. It is asked twice: before the spawn
  (`had`) and after it (the last line).
- `caught.write(Caught)` is a [message](messages.md): written at once, not a command.
- `commands.spawn((..))` asks for an entity with these five components.
- The last line counts again, and gets the same number. Over the three presses of the
  recording it counted 0, 1 and 2, never the star just asked for (a check).

What happens next is in the log of frame 20. `press` is in the set `Order::Input`, and
`Order::Rules` is ordered after it, so Bevy carries the command out between the two:

```text
Input: press
  writes Caught, asks for a Star
  hook: on_add of Star
  observer: On<Add<Star>>
Rules: count
  reads Caught the frame it was sent
  observer: On<Scored>
Rules: welcome
  Added<Star>: this frame's star
```

- The star's `on_add` hook and the observer run **at the moment the command is carried
  out**, after `press` has returned and before `count` starts
  ([Setup and teardown of one object](objects.md)).
- `count` gives a command of its own, `commands.trigger(Scored)`. The observer `cheer`
  runs when that one is carried out: after `count`, before `welcome`.
- `welcome` is after `press`, so it finds the star in this frame.
- `early_reader` is *before* `press`. It finds the star in frame 21.

## Getting the entity's id at once

`commands.spawn(..).id()` returns the `Entity` straight away, although the entity is not
there yet. You may keep it, put it in a component, and give more commands for it:

```rust
let coin = commands.spawn(Coin).id();
commands.entity(coin).insert(Transform::from_xyz(10.0, 0.0, 0.0));
```

Commands are carried out in the order they were given, so this works. What does not
work is `query.get(coin)` in the same system.

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Take `.chain()` off the sets, so `welcome` has no order to `press` | In the run that was tried Bevy put `welcome` before `press`: `welcome` found each star a frame late ("Added<Star>: this frame's star" in frame 21, not 20). The hook and the observer still ran in frame 20, right after `press` |
| Put `count` before `press` | The star's hook and observer are unchanged; `count`'s own command (`trigger(Scored)`) now runs before `press` |
| Give a command for an entity that is gone (tried: `despawn`, then `insert` on the same id) | **The program stops** when the commands are carried out: "Encountered an error in command ...: Entity despawned: The entity with ID 120v0 is invalid". A second `despawn` alone is let through. With `try_insert` and `try_despawn` instead, the program goes on and all 29 checks pass: use the `try_` forms whenever something else may have despawned the entity first |
| Take `(load, build).chain()` apart in `Startup` | `build` asks for the resource that `load` inserts with a command, and the program stops: "Resource does not exist" ([Startup systems](startup.md#try-changing)) |

## Common mistakes

- **Spawn, then look for it in the same system.** Keep the id from `.id()`, or do the
  second half in a system ordered after this one.
- **Despawning something twice**, from two systems in the same frame (a bullet that
  hits two things). Check with a marker, or let one system own the despawn.
- **Using commands for values.** Moving an entity is `&mut Transform`, not a command.
- **Expecting commands to cross a frame.** They never wait for the next frame: by the
  end of the schedule they are done. To do something next frame, see
  [Recipes](recipes.md#do-something-in-the-next-frame).

## See it in

- [`examples/lifecycle`](../../examples/lifecycle/src/lib.rs): `press`, `count`,
  `welcome`; the checks "a star", "press could not see the star it asked for" and "what
  a state's OnEnter spawns is drawn in that frame".
- [Bevy in brief: entities and commands](../bevy-in-brief.md#entities-and-commands).
