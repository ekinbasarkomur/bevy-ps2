# Menus

Category: [Features](README.md) › UI and text

## What it is

A menu worked with the d-pad: a list or a grid of buttons, toggles and sliders, with a
focus that moves, values that change with left and right, and lists that scroll. The
engine writes the items' text and sends a message when something is chosen, changed or
backed out of.

## Turn it on

Add [`UiPlugin`](../reference.md#uiplugin) beside `Ps2Plugin`. It is a plugin of its
own, so that a game without menus does not carry the code. Then spawn a
[`Menu`](../reference.md#menu) with [`MenuItem`](../reference.md#menuitem) children.

## Smallest example

```rust
App::new().add_plugins((Ps2Plugin, UiPlugin))

commands.spawn((Menu::list(40.0), Anchor::CENTRE)).with_children(|menu| {
    menu.spawn(MenuItem::button("PLAY"));
    menu.spawn(MenuItem::toggle("MUSIC", true));
    menu.spawn(MenuItem::slider("VOLUME", 7, 0, 10));
});

fn menus(mut chosen: MessageReader<MenuChosen>, items: Query<&MyItem>) {
    for message in chosen.read() {
        if let Ok(item) = items.get(message.item) { /* … */ }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Menu::list(row_height)`, `Menu::grid(columns, spacing)` | | A list, or items in rows |
| `.rows(n)` | 0 (all) | Rows shown at once; with more, the menu scrolls |
| `.no_wrap()` | wraps | Past the last item the focus stops instead of going round |
| `active` | `true` | Whether the menu listens to the controller |
| `MenuStyle::scale` | 2 | The text size of an item without a `Text` |
| `MenuStyle::marks` | `("* ", " *")` | Written before and after the item with the focus |
| `MenuItem::slider(..).step(n)` | 1 | How far left and right move a slider |
| `UiInput::confirm` | `South` (✕) | The button that chooses |
| `UiInput::back`, `also_back` | `North` (△), `Some(East)` (○) | The buttons that go back |
| `UiInput::repeat_delay`, `repeat_every` | 0.4 s, 0.12 s | How a held direction repeats |
| `UiInput::actions` | `None` | Three [actions](action-map.md) read instead of the buttons |

## Blender properties

None: this is set in code.

## Example program

- [`screens`](../examples/screens.md): a title menu, options with a toggle, a slider
  and a list of levels that scrolls.
- [`menu`](../examples/menu.md): title, options, game and pause as Bevy states.
- [`gleamway`](../examples/gleamway.md): title, options that are kept, and pause menus.

## Used in

Every example in which `Menu`, `MenuItem`, `MenuStyle`, `UiInput`, `MenuChosen`,
`MenuChanged` or `MenuBack` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Menu` at `examples/gleamway/src/demo.rs` line 344; `MenuItem` at `examples/gleamway/src/lib.rs` line 499; `MenuChosen` at `examples/gleamway/src/demo.rs` line 342; `MenuChanged` at `examples/gleamway/src/lib.rs` line 612; `MenuBack` at line 614 |  |
| [`menu`](../examples/menu.md) | `Menu` at `examples/menu/src/lib.rs` line 196; `MenuItem` at line 178; `MenuStyle` at line 187; `MenuChosen` at line 313; `MenuChanged` at line 314; `MenuBack` at line 315 |  |
| [`screens`](../examples/screens.md) | `Menu` at `examples/screens/src/lib.rs` line 390; `MenuItem` at line 392; `MenuChosen` at line 611; `MenuChanged` at line 612; `MenuBack` at line 613 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- One text per item, rewritten only when it changes. A screen has room for about a
  dozen rows.
- For a d-pad: no pointer, no touch, no scroll bars, text entry, tabs or nested layout.
- A list hides rows by emptying their text, so only text items scroll.
- Every menu with `active: true` listens: set it to false on the one that should wait.

## Guide and reference

- Guide: [Menus, HUDs and screens: 1. A menu](../ui.md#1-a-menu)
- Reference: [`Menu`](../reference.md#menu), [`MenuItem`](../reference.md#menuitem),
  [`MenuStyle`](../reference.md#menustyle), [`UiInput`](../reference.md#uiinput),
  [`MenuChosen`](../reference.md#menuchosen), [`MenuChanged`](../reference.md#menuchanged),
  [`MenuBack`](../reference.md#menuback)
- Related features: [Pause](pause.md), [Anchors and the TV's safe area](safe-area.md),
  [An action map](action-map.md), [Text](text.md)
