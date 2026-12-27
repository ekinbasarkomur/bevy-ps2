# Commands, and when changes apply

"I spawned an entity. Why does my query not find it?" Because `commands.spawn(..)` does
not spawn. It **writes down a wish**, and Bevy carries the wishes out a moment later, at
a known point. In Godot the nearest thing is `call_deferred` and `queue_free`.

Part of [How a game runs](README.md). Shown by [`examples/lifecycle`](example.md). What
`Commands` can do (spawn, insert, despawn) is in
[Bevy in brief: entities and commands](../bevy-in-brief.md#entities-and-commands); this
page is about *when* it is done.

## The smallest one

From `examples/lifecycle/tests/pages.rs`, lines 216-221:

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

From `examples/lifecycle/src/lib.rs`, lines 784-814:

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

From `examples/lifecycle/tests/pages.rs`, lines 224-225:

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

## Used in

Every example in which `.despawn` or `commands.trigger` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bot`](../ecs/the-bot.md#the-bot-example) | `.despawn` at `examples/bot/tests/guide.rs` line 520 | Only in the old code its guide test keeps |
| [`bricks`](../examples/bricks.md) | `.despawn` at `examples/bricks/src/lib.rs` line 348 | A brick that is hit |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `.despawn` at `examples/bumps/src/lib.rs` line 546 | A coin that is taken |
| [`echoes`](../audio/volumes-and-places.md#the-echoes-example) | `.despawn` at `examples/echoes/src/lib.rs` line 299 | The sound that circles, when it is taken away |
| [`embers`](../particles/examples.md#the-embers-example) | `.despawn` at `examples/embers/src/lib.rs` line 672 | The whole scene, before it measures one emitter alone |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `.despawn` at `examples/extras/src/lib.rs` line 478 | The copies of a prop |
| [`gallery`](../examples/gallery.md) | `.despawn` at `examples/gallery/src/lib.rs` line 202 | The prop on show, before the next one |
| [`gleamway`](../examples/gleamway.md) | `.despawn` at `examples/gleamway/src/lib.rs` line 473 | What belonged to the play-through that ended |
| [`guards`](../sight/guards.md#the-guards-example) | `.despawn` at `examples/guards/src/lib.rs` line 752 | Its cast, when its script starts again |
| [`hopper`](../examples/hopper.md) | `.despawn` at `examples/hopper/src/lib.rs` line 311 | A gem's marker, and the gem with it |
| [`lifecycle`](example.md#the-lifecycle-example) | `commands.trigger` at `examples/lifecycle/src/lib.rs` line 837 | An event, answered by its observers |
| [`menu`](../ui.md#the-menu-example) | `.despawn` at `examples/menu/src/lib.rs` line 305 | What drifted about in the game that ended |
| [`platformer`](../2d/bodies.md#the-platformer-example) | `.despawn` at `examples/platformer/src/lib.rs` line 481 | Its cast, when its script starts again |
| [`screens`](../ui/screens.md#the-screens-example) | `.despawn` at `examples/screens/src/lib.rs` line 604 | What belonged to the game that ended |
| [`sparks`](../particles/examples.md#the-sparks-example) | `.despawn` at `examples/sparks/src/lib.rs` line 159 | The emitters there are too many of |
| [`stress`](../measuring/time-and-memory.md#the-stress-example) | `.despawn` at `examples/stress/src/lib.rs` line 185 | The turning shapes, when their number changes |
| [`tweens`](../time/tweens.md#the-tweens-example) | `.despawn` at `examples/tweens/src/lib.rs` line 354 | A shot that has arrived |
| [`walker`](../characters.md#the-walker-example) | `.despawn` at `examples/walker/src/lib.rs` line 519 | The hidden box, once it was counted |
| [`workflow`](../workflow/example.md#the-workflow-example) | `.despawn` at `examples/workflow/src/lib.rs` line 286 | The first guard, to see the spawner make another |

Every example spawns with `Commands`; the table lists the ones that also *despawn* by
hand or trigger an event, where the moment matters most. In `examples/lifecycle` the
checks to read are "a star", "press could not see the star it asked for" and "what a
state's OnEnter spawns is drawn in that frame".

## What it costs

- Console status: **built for the console, not run on one yet**. `examples/lifecycle`
  passes its 35 checks on a PC and in a browser and links for the console (2304 KiB of
  the 4096 KiB a program may have).
- Commands are kept in a list per system and carried out in order; the list keeps its
  room from frame to frame. Spawning many entities in one frame costs what the spawns
  cost, not more for being deferred.

## Related

- [Bevy in brief: entities and commands](../bevy-in-brief.md#entities-and-commands).
- [Setup and teardown of one object](objects.md): what runs when a command is carried
  out.
