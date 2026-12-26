# A text box that types

Category: [Features](README.md) › UI and text

## What it is

Text that is typed out letter by letter, a page at a time, as in a conversation. The
confirm button shows the rest of a page, turns to the next, and after the last page
the engine sends a message.

## Turn it on

Add [`UiPlugin`](../reference.md#uiplugin) beside `Ps2Plugin`, then spawn a
[`TextBox`](../reference.md#textbox) beside a `Text` and a `TextStyle` whose `wrap` is
the box's width.

## Smallest example

```rust
use bevy_ps2::{TextBox, TextBoxFinished};

commands.spawn((
    // 30 letters a second, three lines to a page.
    TextBox::new("Welcome, traveller. The road north is closed…", 30.0, 3).prompt("PRESS X"),
    Text::new("", 2, WHITE),                    // size and colour; the words come from the box
    TextStyle { align: Align::Left, valign: VAlign::Top, wrap: 528, ..Default::default() },
    Transform::from_xyz(-264.0, -140.0, 6.0),   // the box's top left corner
));

fn after_talk(mut finished: MessageReader<TextBoxFinished>, mut commands: Commands) {
    for message in finished.read() {
        commands.entity(message.entity).despawn();
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `TextBox::new(text, letters_per_second, lines_per_page)` | | All three are given |
| `speed` | | Letters a second; 0 shows each page at once |
| `lines` | | Lines to a page |
| `.prompt("PRESS X")` | none | Blinks under the bottom right corner while a page waits |
| `active` | `true` | Whether confirm is listened to |
| `say(text)` | | Gives it more to say, and starts again |
| `page()`, `pages()`, `waiting()`, `finished()` | | Where it is |
| `UiInput::confirm` | `South` (✕) | The button that turns the page |

## Blender properties

None: this is set in code.

## Example program

- [`screens`](../examples/screens.md): ✕ in the game opens a box on a panel that types
  two pages of text.
- [`gleamway`](../examples/gleamway.md): a text box in a whole game.

## Used in

Every example in which `TextBox`, `TextBoxFinished` or `UiInput` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `TextBox` at `examples/gleamway/src/demo.rs` line 345; `TextBoxFinished` at `examples/gleamway/src/lib.rs` line 796 |  |
| [`screens`](../examples/screens.md) | `TextBox` at `examples/screens/src/lib.rs` line 587; `TextBoxFinished` at line 734 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- One text, rewritten once per new letter.
- The text is broken into lines between words. A word is typed on the line it will end
  on, so nothing jumps.
- The box keeps showing its last page until the game despawns it.
- A text box and a menu both listen to confirm: set the menu's `active` to false while
  a box is open over it.
- No text entry, and no picture of who is speaking: that is the game's to draw.

## Guide and reference

- Guide: [Menus, HUDs and screens: 6. A text box](../ui.md#6-a-text-box)
- Reference: [`TextBox`](../reference.md#textbox),
  [`TextBoxFinished`](../reference.md#textboxfinished), [`UiInput`](../reference.md#uiinput)
- Related features: [Text](text.md), [Fonts from a picture](fonts.md),
  [Panels, bars and icons](panels-and-bars.md), [Menus](menus.md)
