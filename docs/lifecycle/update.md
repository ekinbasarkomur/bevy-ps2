# Update systems

A system in `Update` runs **once every frame**: 50 times a second on a PAL console, 60
on an NTSC one. Nearly all of a game is here. In Godot this is `_process(delta)`, with
one difference that changes everything: the system is not on an object. It runs once and
its query gives it all the objects.

Part of [How a game runs](README.md). Shown by `examples/lifecycle`.

## The smallest one

```rust
#[derive(Component)]
struct Coin { speed: f32 }

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Update, fall).run();
}

/// Every frame, for every entity with a `Coin` and a `Transform`.
fn fall(time: Res<Time>, mut coins: Query<(&Coin, &mut Transform)>) {
    for (coin, mut at) in &mut coins {
        at.translation.y -= coin.speed * time.delta_secs();
    }
}
```

What the parameters mean:

| Parameter | Gives the system |
|---|---|
| `Query<(&Coin, &mut Transform)>` | Every entity that has both components: `Coin` to read, `Transform` to change |
| `Query<Entity, With<Enemy>>` | The entities that have an `Enemy`, without reading it (Godot's group) |
| `Res<Time>` | A resource to read. `time.delta_secs()` is the length of the frame: multiply every speed by it |
| `ResMut<Score>` | A resource to change |
| `Commands` | A way to ask for spawns, despawns and inserts: [Commands](commands.md) |
| `MessageReader<T>`, `MessageWriter<T>` | Notes between systems: [Messages](messages.md) |

A system may ask for any mix of these, in any order. With no coin in the game `fall`
still runs, and its loop goes round zero times.

## Runs when

| Written as | Runs |
|---|---|
| `.add_systems(Update, fall)` | Every frame, from the first one |
| `.add_systems(Update, fall.run_if(in_state(Game::Playing)))` | Every frame in which the state is `Game::Playing`: [States](states.md) |
| `.add_systems(Update, fall.run_if(any_with_component::<Coin>))` | Every frame in which at least one `Coin` exists |
| `.add_systems(Update, (a, b))` | Both every frame, **in an order Bevy picks** |
| `.add_systems(Update, (a, b).chain())` | Both every frame, `a` then `b` |
| `.add_systems(Update, a.before(b))`, `b.after(a)` | The same, said from one side |

Where `Update` sits in the frame: after the controller has been read and states have
changed, before the engine moves and draws anything
([the whole order](overview.md#what-runs-when)).

## Order: nothing is promised unless you say it

Two systems in the same schedule run one after the other (the console has one core, and
the engine never runs two at once), but **which one first is Bevy's choice**, and the
choice can change when you add a third system. `examples/lifecycle` has two systems with
no order between them, and counts:

```rust
                // No order between these two: Bevy may run either first.
                (left, right).run_if(in_state(Game::Title)),
```

In one run of twenty title frames `left` ran before `right` 19 times and after it once
(the example prints the two numbers). If `right` needs what `left` did in the same
frame, that is a bug that shows one frame in twenty.

There are three ways to give an order.

**1. `.chain()`**, for a few systems that belong together:

```rust
                (early_reader, press).chain().in_set(Order::Input),
```

**2. `.before()` and `.after()`**, for one system against another, or against a set:

```rust
                always.before(Order::Input),
```

**3. System sets**, for a game with more than a handful of systems. A set is a name for
a step of the frame; you order the steps once and then say which step each system is in.
The example has three:

```rust
/// The three steps of `Update`, always in this order.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Order {
    /// What the player asked for.
    Input,
    /// What follows from it.
    Rules,
    /// What is shown. This one also runs while the game is paused.
    Show,
}
```

```rust
        // The three steps of `Update` in order; the first two only while the game runs.
        .configure_sets(Update, (Order::Input, Order::Rules, Order::Show).chain())
        .configure_sets(
            Update,
            (Order::Input, Order::Rules).run_if(in_state(Play::Running)),
        )
```

Line by line:

- `configure_sets(Update, (..).chain())`: in `Update`, everything in `Order::Input` runs
  before everything in `Order::Rules`, and that before `Order::Show`.
- The second `configure_sets` puts a run condition on two whole sets: every system in
  them stops while the game is not running. One line pauses the game's rules
  ([Sub-states and pausing](pause.md)).
- `.in_set(Order::Input)` on a system (or on a chained group, as above) puts it in the
  step. Inside one set the order is again open unless you chain.

The log of an ordinary frame of play shows the three steps:

```text
Update: always
Input: early_reader
Input: press
Rules: count
Rules: welcome
Show: hits
```

## What an order also buys: commands are carried out in between

When `press` asks for a star with `commands.spawn(..)` and `welcome` is ordered after
it, Bevy carries out the command between the two, so `welcome` finds the star **in the
same frame**. Without an order between them it may find it a frame later. More on
[Commands](commands.md).

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`); the lists are
what the example logged.

| Change | What happens |
|---|---|
| Take `.chain()` off the first `configure_sets` | The steps lose their order. In the run that was tried, Bevy ran `count`, `always`, `early_reader`, `hits`, `welcome`, `press`: the star's message was written by `press` at the end of frame 20 and read by `count` in frame 21, so the score came a frame late, and 9 of the 29 checks failed. Another build may pick another order |
| Put `count` before `press` (`(early_reader, count, press).chain()`) | `count` reads each `Caught` a frame after it was sent. The game is over one frame later (frame 62 instead of 61) |
| Take `.run_if(in_state(Play::Running))` off the sets | `early_reader`, `press`, `count` and `welcome` run in every frame: on the title (frame 2) and on the pause screen (frame 35) too. ✕ would catch a star on the title. The half-second timer, ticked by a system of these sets, rings in frames 45 and 70 instead of 46 only: it now counts the frame of the pause, and goes on after the game is over |
| Take `.after(TransformSystems::Propagate)` off `after_transforms` | Two checks fail ("the tween moved the square after Update", "after transforms, the GlobalTransform is this frame's"): in the run that was tried Bevy put it before the engine's jobs. An order must be said: see [ordering against the engine](engine.md#ordering-against-the-engine) |

## Common mistakes

- **Relying on the order of the list.** `(a, b)` is not "a then b". Only `.chain()` is.
- **One system per object.** Do not write `move_player`, `move_enemy1`, `move_enemy2`.
  Write `walk` once, over everything with the component.
- **Forgetting `delta_secs()`.** "2 pixels a frame" is a fifth faster at 60 Hz than at
  50 Hz ([Time and the fixed frame](fixed-frame.md)).
- **Doing in `Update` what should happen once.** Spawning in `Update` without a
  condition spawns every frame ([Startup systems](startup.md#try-changing)).
- **Changing what the engine moves, in `Update`, and expecting to see the result
  there.** Tweens, animations and characters move after `Update`:
  [The engine's place in the frame](engine.md).

## See it in

- [`examples/lifecycle`](../../examples/lifecycle/src/lib.rs): the sets `Order`, the
  systems `left` and `right`, the checks "a star" and "two systems without an order".
- [`examples/quads`](../../examples/quads/src/lib.rs): two `Update` systems over 500
  entities.
- [`examples/motor`](../../examples/motor/src/lib.rs): a game whose `Update` only writes
  what characters want; the engine moves them.
