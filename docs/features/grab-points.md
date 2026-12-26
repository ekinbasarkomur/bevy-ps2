# Grab points and vaulting

Category: [Features](README.md) › Collision and movement

## What it is

A ledge (a grab point) is an edge a character can take hold of: where a floor that can
be stood on meets a wall below it. The asset converter finds them in a level's `COL_`
collection. In the game, `vault_check` says whether the character in front of one can
vault it (waist to chest high) or grab it (higher). The move itself is the game's.

## Turn it on

Nothing in Blender: the converter writes the ledges into every `COL_` file. In the
game, read them once with [`Ledges::load`](../reference.md#ledges) and ask
[`vault_check`](../reference.md#vault_check). A game that never asks pays nothing: the
ledges are not read into memory and none of this code is in the program.

## Smallest example

```rust
// Once, when the level has loaded:
commands.insert_resource(Grabs(Ledges::load("Island")));

// The ✕ button: vault, grab, or an ordinary jump.
if pad.just_pressed(GamepadButton::South) {
    match vault_check(collision, &grabs.0, feet, facing, &Climber::default()) {
        Some(LedgeMove::Vault(vault)) => { /* a short arc to vault.over_to */ }
        Some(LedgeMove::Grab(grab)) => { /* hang: feet at grab.hang, hands at grab.hands */ }
        None => {}
    }
}
```

## Settings and defaults

The rule ([`LedgeRules`](../reference.md#ledgerules); the converter's options change it
for a file) and the character ([`Climber`](../reference.md#climber)):

| Setting | Default | What it is |
|---|---|---|
| `top` (`--ledge-top`) | 0.8 | The floor faces up within about 37° of level |
| `wall` (`--ledge-wall`) | 0.35 | The wall is within about 20° of upright |
| `min_length` (`--ledge-length`) | 0.3 | Metres: a shorter piece is no ledge |
| `min_drop` (`--ledge-drop`) | 0.5 | Metres down to the ground in front: less is a step |
| `headroom` (`--ledge-headroom`) | 1.8 | Metres of room above the floor |
| `cell` (`--ledge-cell`) | 4.0 | Side of a lookup square, metres |
| `Climber`: `radius`, `height` | 0.35, 1.8 | The character's capsule |
| `Climber`: `vault_low`, `vault_high` | 0.5, 1.3 | Ledges this high above the feet are vaulted |
| `Climber`: `grab_high` | 2.3 | Higher ones, up to this, are grabbed |

## Blender properties

- [`COL_<Name>` collections](../properties/COL.md): where the ledges are found.
- [`NoGrab`](../properties/NoGrab.md): none of the object's edges are ledges.
- [`Ledge`](../properties/Ledge.md): the open edges of its floors count too.

## Example program

- [`ledges`](../examples/ledges.md): a character vaults a fence and a low block, grabs
  a high one and pulls itself up; no ledge on a block under a low roof.
- [`climb`](../examples/climb.md): a grab that starts a climb.

## Used in

Every example in which `Ledges`, `vault_check`, `Vault`, `Grab`, `Climber` or `LedgeRules`
is found (looked for by `tools/doc-page.py index` in every example's code, asset scripts
and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `Ledges` at `examples/climb/src/lib.rs` line 102; `vault_check` at line 361; `Grab` at line 285; `LedgeRules` at line 213 |  |
| [`ledges`](../examples/ledges.md) | `Ledges` at `examples/ledges/src/lib.rs` line 113; `vault_check` at line 329; `Vault` at line 340; `Grab` at line 353; `Climber` at line 49; `LedgeRules` at line 223 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- `Ledges::near` looks only at the squares within its reach and allocates nothing.
- The floor and the wall must share the edge, as in one mesh.
- A long ledge is cut where it crosses from one square into the next.
- Not yet: ledges on things that move.

## Guide and reference

- Guide: [Collision: 2d. Grab points and vaulting](../collision.md#2d-grab-points-and-vaulting),
  [From Blender to the PS2: Grab points](../BLENDER.md#grab-points)
- Reference: [`Ledges`](../reference.md#ledges), [`vault_check`](../reference.md#vault_check),
  [`Vault`](../reference.md#vault), [`Grab`](../reference.md#grab),
  [`Climber`](../reference.md#climber), [`LedgeRules`](../reference.md#ledgerules)
- Related features: [Climbing](climbing.md), [Hands on points](hand-ik.md),
  [Level collision from Blender](level-collision.md)
