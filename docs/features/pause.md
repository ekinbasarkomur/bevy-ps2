# Pause

Category: [Features](README.md) › UI and text

## What it is

Pausing is Bevy's own: a state that the game's systems are tied to, and the game's
clock. While the clock stands still, everything the engine moves by itself stops, and
the menus, the fade and text boxes carry on.

## Turn it on

Call `pause()` on Bevy's `Time<Virtual>`. For screens as states, a game adds
`bevy_state` to its own `Cargo.toml`: it is not part of the engine's dependencies.

```toml
bevy_state = { version = "0.20", default-features = false, features = ["bevy_app", "critical-section"] }
```

## Smallest example

```rust
fn play(gamepads: Query<&Gamepad>, mut next: ResMut<NextState<Screen>>) {
    if gamepads.iter().any(|pad| pad.just_pressed(GamepadButton::Start)) {
        next.set(Screen::Paused);
    }
}

fn open_pause_menu(mut commands: Commands, mut clock: ResMut<Time<Virtual>>) {
    clock.pause();
    commands
        .spawn((DespawnOnExit(Screen::Paused), Menu::list(40.0), Anchor::CENTRE))
        .with_children(|menu| {
            menu.spawn(MenuItem::button("RESUME"));
        });
}

fn resume_clock(mut clock: ResMut<Time<Virtual>>) {
    clock.unpause();
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Time<Virtual>::pause()`, `unpause()` | running | Stops the game's clock: tweens, delays, cooldowns, sprite and scene animations, `FixedUpdate` |
| `run_if(in_state(Screen::Game))` | | Stops the game's own systems; its entities stay and are still drawn |
| `DespawnOnExit(Screen::Paused)` | | Removes the pause menu when the state is left |
| A resource of the game's own | | `struct Paused(bool)` does the same without `bevy_state` |

## Blender properties

None: this is set in code.

## Example program

- [`screens`](../examples/screens.md): START pauses; the game's systems do not run and
  its clock stands still while the pause menu works.
- [`menu`](../examples/menu.md): a pause screen as a Bevy state.
- [`gleamway`](../examples/gleamway.md): a pause menu in a whole game.

## Used in

Every example in which `Paused` or `.pause` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Paused` at `examples/gleamway/src/demo.rs` line 322; `.pause` at `examples/gleamway/src/lib.rs` line 826 |  |
| [`menu`](../examples/menu.md) | `Paused` at `examples/menu/src/lib.rs` line 66 |  |
| [`screens`](../examples/screens.md) | `Paused` at `examples/screens/src/lib.rs` line 142; `.pause` at line 540 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet** with the menus of
  `UiPlugin`. `menu` ran on a console when it still drew its menus by hand.
- `bevy_state` has a size: `menu` with it took 2490 KiB of the 4096 KiB a console
  program may have, where a 2D game of similar size without it took 2228 KiB.
- `Time::delta_secs()` is 0 while the clock is paused.
- The engine has no pause button of its own: which button pauses is the game's.

## Guide and reference

- Guide: [Menus, HUDs and screens: 5. Pause](../ui.md#5-pause)
- Reference: [`UiPlugin`](../reference.md#uiplugin), [`Menu`](../reference.md#menu)
- Related features: [Menus](menus.md), [Timers, delays and cooldowns](timers.md),
  [Tweens](tweens.md), [Fades between screens](fades.md)
