# An autosave with its notice

Category: [Features](README.md) › Saving and files

## What it is

A console game that saves by itself says so first, and asks that the memory card stay in.
[`Autosave`](../reference.md#autosave) does the waiting: the game asks for a save at a
checkpoint, the notice comes on, the save is written, the notice stays long enough to be
read, and a message carries the result.

## Turn it on

Add [`AutosavePlugin`](../reference.md#autosaveplugin), beside a
[`Saves`](../reference.md#saves-1) resource. A game that does not add it runs none of it.

## Smallest example

```rust
app.add_plugins(AutosavePlugin);

// A line of text of your own; the engine fills in the words while they are due.
commands.spawn((
    SaveNotice::new("SAVING - DO NOT REMOVE THE MEMORY CARD"),
    Text::new("", 1, Color(255, 255, 255)),
    Transform::from_xyz(0.0, -200.0, 5.0),
));

fn checkpoint(mut autosave: ResMut<Autosave>, progress: Res<Progress>) {
    autosave.request("progress", progress.to_bytes());
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `lead_frames` | 2 | Frames the notice is drawn before the write |
| `hold_frames` | 50 | Frames it stays after the write |
| `interval_frames` | 1500 | The fewest frames between two writes (half a minute at 50 Hz) |
| `Autosave::new(lead, hold, interval)` | | With other timings |
| `request(name, bytes)`, `request_slot(slot, summary, stamp, bytes)` | | What to save when the next write is due |
| `showing()`, `pending()`, `last()`, `writes()` | | For a notice drawn by the game itself, and to see how it went |
| [`SaveNotice`](../reference.md#savenotice) | | Component beside a `Text`: the words while the notice is due, empty otherwise |
| [`Autosaved`](../reference.md#autosaved) | | Message with the result of each write |

## Blender properties

None: this is set in code.

## Example program

- [`slots`](../examples/slots.md): an autosave with its notice, checked frame by frame.
- [`launches`](../examples/launches.md): a start counter written by the autosave.
- [`gleamway`](../examples/gleamway.md): an autosave into a slot in a whole small game.

## Used in

Every example in which `AutosavePlugin`, `Autosave`, `Autosaved` or `SaveNotice` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `AutosavePlugin` at `examples/gleamway/src/lib.rs` line 314; `Autosave` at `examples/gleamway/src/demo.rs` line 339; `Autosaved` at line 343; `SaveNotice` at line 346 |  |
| [`launches`](../examples/launches.md) | `AutosavePlugin` at `examples/launches/src/lib.rs` line 117; `Autosave` at line 118; `Autosaved` at line 174 |  |
| [`slots`](../examples/slots.md) | `AutosavePlugin` at `examples/slots/src/lib.rs` line 185; `Autosave` at line 186; `Autosaved` at line 436; `SaveNotice` at line 232 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The game stands still during the write, with the notice on screen. Writing without
  stopping the game is not done.
- A request made while another waits replaces it: the newest data is what gets written,
  and never more often than the interval. The first request of a run does not wait.
- React to a failure through `Autosaved` once, not every frame.

## Guide and reference

- Guide: [Saves: Step 5: an autosave with its notice](../saves.md#step-5-an-autosave-with-its-notice)
- Reference: [`AutosavePlugin`](../reference.md#autosaveplugin),
  [`Autosave`](../reference.md#autosave), [`Autosaved`](../reference.md#autosaved),
  [`SaveNotice`](../reference.md#savenotice)
- Related features: [Saves](saves.md), [Save slots](save-slots.md), [Text](text.md)
