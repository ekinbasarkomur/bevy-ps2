# An action map

Category: [Features](README.md) › Input

## What it is

A game that asks "is ✕ pressed?" everywhere cannot let the player choose another
button. With the action map the game names what a player can do, binds each of those
to buttons, sticks or d-pad directions in one place, and from then on reads actions.

## Turn it on

Bind something on the [`Actions`](../reference.md#actions) resource, which every game
has. The map is worked out once a frame only in a game that binds something: a game
that binds nothing has none of its code.

## Smallest example

```rust
const JUMP: Action = Action(0);
const MOVE: Action = Action(1);

fn setup(mut actions: ResMut<Actions>) {
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
}

fn play(actions: Res<Actions>) {
    let player = actions.player(Port::ONE);
    if player.just_pressed(JUMP) { /* … */ }
    let walk = player.axis(MOVE);
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Action(n)` | | One thing a player can do, by number: 0 to 15 |
| `actions.bind(action, binding)` | no bindings | Adds a binding for both players; up to four per action and player |
| `actions.player(port)` | | That player's [`ActionMap`](../reference.md#actionmap), to read |
| `pressed`, `just_pressed`, `just_released` | | Held; went down this frame; came up this frame |
| `value(action)`, `axis(action)` | | The action as one number, or as a direction of length up to 1 |
| `player_mut(port).rebind(action, binding)` | | Makes this the action's only binding, for one player: what an options screen does |
| `unbind`, `clear`, `bindings(action)` | | The smaller steps, and the list for the screen |

The kinds of [`Binding`](../reference.md#binding) are `Button`, `Pair`, `Axis`,
`Positive`, `Negative`, `LeftStick`, `RightStick` and `Dpad`.

## Blender properties

None: this is set in code.

## Example program

- [`players`](../examples/players.md): two players read by actions; one swaps a button
  while playing, for that player only.
- [`gleamway`](../examples/gleamway.md): a whole game read through actions.

## Used in

Every example in which `Actions`, `ActionMap`, `Action` or `Binding` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Actions` at `examples/gleamway/src/lib.rs` line 381; `Action` at line 73; `Binding` at line 418 |  |
| [`players`](../examples/players.md) | `Actions` at `examples/players/src/lib.rs` line 145; `Action` at line 44; `Binding` at line 150 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A fixed size: two players, 16 actions (`Actions::MAX_ACTIONS`), four bindings per
  action and player (`Actions::MAX_BINDINGS`). It allocates nothing.
- When an action has several bindings, the one pushed furthest counts.
- A player without a controller has every action let go.
- The engine does not save bindings: keeping a player's choice is the game's.

## Guide and reference

- Guide: [Input: An action map](../input.md#an-action-map)
- Reference: [`Actions`](../reference.md#actions), [`ActionMap`](../reference.md#actionmap),
  [`Action`](../reference.md#action), [`Binding`](../reference.md#binding)
- Related features: [The controller](gamepad.md),
  [A second controller](second-controller.md), [Menus](menus.md)
