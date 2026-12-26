# Sounds placed in the world

Category: [Features](README.md) › Sound

## What it is

A sound can belong to a place. Put a `SoundEmitter` on an entity that has a
`Transform`, and it is heard louder the nearer it is to the listener, and from the
speaker on the side it is on.

## Turn it on

Add the [`SoundEmitter`](../reference.md#soundemitter) component. Its work is a job
enlisted when the first emitter appears: it costs nothing unless used. A game that
pans nothing is still mixed for one speaker, as before.

## Smallest example

```rust
// A waterfall: heard within 30 units of it, loudest right at it.
commands.spawn((
    SoundEmitter::looped(sounds.waterfall, 30.0),
    Transform::from_xyz(4.0, 0.0, -12.0),
));

// To listen from somewhere other than the camera:
commands.spawn((Player, SoundListener, Transform::default()));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SoundEmitter::new(sound, range)` | | Plays once from when it is added |
| `SoundEmitter::looped(sound, range)` | | Repeats while the entity has it and is in range |
| `range` | | The distance at which it is no longer heard; loudness falls in a straight line to there |
| `.with_volume(v)` | 255 | How loud right at the listener, 0 to 255 |
| `.with_group(g)` | `Group::Effects` | Its [`Group`](../reference.md#group) |
| `voice()`, `finished()` | | The voice it plays on now; whether a sound that is not looped has played |
| [`SoundListener`](../reference.md#soundlistener) | the first `Camera3d` | Who hears; in a game with neither, the middle of the screen |
| `Audio::set_pan(voice, pan)` | 0 | By hand: −127 left speaker only, 127 right only |

## Blender properties

None: this is set in code.

## Example program

- [`echoes`](../examples/echoes.md): a sound that circles the listener, with the left
  and the right speaker's levels as two bars.
- [`gleamway`](../examples/gleamway.md): a humming thing in the world.

## Used in

Every example in which `SoundEmitter` or `SoundListener` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](../examples/echoes.md) | `SoundEmitter` at `examples/echoes/src/lib.rs` line 282; `SoundListener` at line 142 |  |
| [`gleamway`](../examples/gleamway.md) | `SoundEmitter` at `examples/gleamway/src/world.rs` line 442; `SoundListener` at line 323 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. There the driver is
  asked for two channels at the first frame mixed for two speakers; whether that is
  heard as a blip is not known.
- A looped emitter holds one of the eight voices while in range: more than eight in
  earshot at once will not all play.
- Only left and right: ahead, behind, above and below sound alike, in the middle.
- A frame with a panned sound costs between a third more and twice the mixing of a
  frame for one speaker. Not timed on a console.
- The entity of a sound that has played once is not despawned for you.

## Guide and reference

- Guide: [Sound and music: Sounds in the world](../audio.md#sounds-in-the-world),
  [One speaker or two](../audio.md#one-speaker-or-two)
- Reference: [`SoundEmitter`](../reference.md#soundemitter),
  [`SoundListener`](../reference.md#soundlistener), [`Audio`](../reference.md#audio)
- Related features: [Sound effects](sound-effects.md),
  [Volume groups, fades and crossfades](volume-groups.md)
