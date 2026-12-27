# Menus, HUDs and screens

How to give a game a title menu, an options screen, a HUD that sits in the corners of
any TV, a pause screen, a box that types text out, and a fade from one screen to the
next. It is a small kit for a controller's d-pad, not a layout engine: a menu is a list
(or a grid) of items, a panel is a stretched picture, and everything else is the
quads, sprites and text of [2D games](2d.md). `examples/screens` uses all of it and is
the place to copy from:

```sh
./x pc screens --run        # or: ./x web screens --run, ./x ps2 screens --run
```

**Not yet run on a console.** Everything on this page is checked on PC and in a browser
(`examples/screens`, 19 checks, and unit tests). The console build compiles; it has not
been started on a PlayStation 2 yet.

| Want | Add | Cost on a console (estimates until measured) |
|---|---|---|
| A menu: buttons, toggles, sliders | `Menu`, `MenuItem` | one text per item; text is rewritten only when it changes |
| A list longer than its box | `Menu::rows` | the same |
| Other buttons for confirm and back | `UiInput` (resource) | none |
| A panel of any size from a small picture | `NineSlice` | nine sprites |
| A health bar | `Bar` | two quads |
| A place in a corner, on PAL and NTSC | `Anchor`, `SafeArea` | a few instructions per anchored entity per frame |
| A fade between screens | `Fade` (resource) | while it runs: one sprite the size of the screen, blended |
| Text typed out, in pages | `TextBox` | one text; rewritten once per new letter |

## 0. Add the plugin

The kit is a plugin of its own, so that a game without menus does not carry it:

```rust
use bevy_ps2::{Ps2Plugin, UiPlugin};

App::new().add_plugins((Ps2Plugin, UiPlugin))
```

Without `UiPlugin` the components below do nothing. With it and nothing on screen, it
costs a handful of systems that find nothing to do.

## 1. A menu

A menu is an entity with a `Menu`; its items are its children, each with a `MenuItem`.
The first item is at the menu's own place and the others follow below it.

```rust
use bevy_ps2::{Anchor, Menu, MenuItem};

#[derive(Component, Clone, Copy, PartialEq)]
enum Item { Play, Music, Volume }

fn open_title(mut commands: Commands) {
    commands
        .spawn((Menu::list(40.0), Anchor::CENTRE))        // rows 40 pixels apart
        .with_children(|menu| {
            menu.spawn((Item::Play, MenuItem::button("PLAY")));
            menu.spawn((Item::Music, MenuItem::toggle("MUSIC", true)));
            menu.spawn((Item::Volume, MenuItem::slider("VOLUME", 7, 0, 10)));
        });
}
```

That is a working menu:

- **Up and down** (the d-pad or the left stick) move the focus. Held down, a direction
  repeats: once at first, again after 0.4 s, then every 0.12 s. Past the last item the
  focus goes round to the first; `Menu::list(40.0).no_wrap()` makes it stop instead.
- The plugin writes each item's `Text`: `PLAY`, `MUSIC < ON >`, `VOLUME < 7 >`. The
  item with the focus is in another colour and marked: `* PLAY *`. `MenuStyle` sets the
  two colours, the marks and the text's size (`Menu::list(40.0).style(MenuStyle { .. })`).
  An item that already has a `Text` when it is spawned keeps that text's size; add a
  `TextStyle` beside it for a font of your own or a shadow.
- **✕ confirms**: on a button it sends `MenuChosen`, on a toggle it switches it.
- **Left and right** change the item with the focus: a toggle switches, a slider moves
  by its step (`MenuItem::slider(..).step(5)`) and stops at its ends. Both send
  `MenuChanged` with the new value (1 or 0 for a toggle).
- **△ or ○ goes back**: `MenuBack`.

The game answers the messages. The item's entity is in the message, so a component of
your own on it (`Item` above) says which it was:

```rust
use bevy_ps2::{MenuBack, MenuChanged, MenuChosen};

fn menus(
    mut chosen: MessageReader<MenuChosen>,
    mut changed: MessageReader<MenuChanged>,
    mut back: MessageReader<MenuBack>,
    items: Query<&Item>,
    mut settings: ResMut<Settings>,
) {
    for message in chosen.read() {
        if items.get(message.item) == Ok(&Item::Play) { /* start the game */ }
    }
    for message in changed.read() {
        match items.get(message.item) {
            Ok(Item::Music) => settings.music = message.value == 1,
            Ok(Item::Volume) => settings.volume = message.value,
            _ => {}
        }
    }
    for _ in back.read() { /* close this screen */ }
}
```

The messages are sent before the game's `Update` systems run, in the frame of the
press. `message.index` is the item's place in the menu, which is enough for a list of
save files or levels. A value can also be read from the item at any time
(`MenuItem::value()`, `is_on()`), and `Menu::focus` says, and sets, where the focus is.

**A list that scrolls.** `Menu::list(32.0).rows(3)` shows three rows at a time and
scrolls to keep the focus in view; `Menu::scroll` is the first row shown, for drawing
"more" arrows. Rows out of view have no text.

**A grid.** `Menu::grid(4, Vec2::new(120.0, 40.0))` puts four items in a row; left and
right then move the focus too (on items that have no value to change).

**Two menus on one screen.** Every menu with `active: true` listens. Set `active` to
false on the one that should wait, as `examples/screens` does while its list of levels
is open, and on a menu whose choice has started a fade.

**Other buttons.** `UiInput` is a resource:

```rust
use bevy_ps2::{UiActions, UiInput};

fn setup(mut input: ResMut<UiInput>) {
    // ○ confirms and ✕ goes back, as on Japanese games.
    input.confirm = GamepadButton::East;
    input.back = GamepadButton::South;
    input.also_back = None;
}
```

For buttons the player can change, hand the menus three [actions](input/more.md#an-action-map)
instead; the buttons above are then not read at all:

```rust
const UI_MOVE: Action = Action(10);
const UI_OK: Action = Action(11);
const UI_BACK: Action = Action(12);

fn setup(mut actions: ResMut<Actions>, mut input: ResMut<UiInput>) {
    actions.bind(UI_MOVE, Binding::Dpad);
    actions.bind(UI_MOVE, Binding::LeftStick);
    actions.bind(UI_OK, Binding::Button(GamepadButton::South));
    actions.bind(UI_BACK, Binding::Button(GamepadButton::North));
    input.actions = Some(UiActions { navigate: UI_MOVE, confirm: UI_OK, back: UI_BACK });
}
```

`UiInput::port` is whose controller works the menus (player 1's unless changed).

Sixteen items or sixty make no difference to the plugin, which keeps no list of its
own; each item is an entity with a text, and a screen has room for about a dozen rows.

## 2. Panels, bars and icons

**A panel** is a small picture stretched to any size without its corners being
stretched with it. Draw a box of, say, 16 by 16 texels with a border; `NineSlice` cuts
it into three by three pieces, draws the corners as they are, stretches the edges along
their side and the middle both ways.

```rust
use bevy_ps2::NineSlice;

let panel = display.load_image_asset("panel.qoi")?;
commands.spawn((
    // Corners of 4 texels; the panel is 300 by 120 pixels on screen.
    NineSlice::new(panel, 4, Vec2::new(300.0, 120.0)),
    Transform::from_xyz(0.0, -150.0, 5.0),
));
```

- `.scale(2)` draws the corners and edges at twice their size, for pixel art that is
  doubled everywhere else.
- `.region((16, 0, 32, 16))` takes the picture from a part of a larger texture (a frame
  of a sheet: `sheet.region(n)`), so panels, icons and tiles can share one.
- `size`, `tint` and `opacity` may change at any time; the panel is redrawn when they do.
- It is centred on its entity, like a sprite. A panel smaller than two corners gets
  smaller corners.

**A bar** fills from the left as far as its value says, in whole pixels:

```rust
use bevy_ps2::Bar;

commands.spawn((
    Health,
    Bar::new(Vec2::new(140.0, 12.0), Color(220, 60, 70), Color(60, 20, 40)),   // fill, back
    Transform::from_xyz(-200.0, 200.0, 5.0),
));

fn show_health(player: Res<Player>, mut bars: Query<&mut Bar, With<Health>>) {
    for mut bar in &mut bars {
        // Only when it differs: a write is what makes the plugin redraw the bar.
        if bar.value != player.health { bar.value = player.health; }     // 0 to 1
    }
}
```

`back: None` draws only the filled part, for a bar on a picture of its own. For a bar
with a frame, put the bar on a panel: spawn it as the panel's child, a little in front.

**An icon** is a sprite from a sheet, which needs nothing new:
`sheet.sprite(3, Vec2::splat(16.0))` ([sprite sheets](2d/sheets-and-tiles.md#sprite-sheets-and-animation)).

Panels and bars are made of ordinary sprites and quads: the plugin keeps nine sprites
(two quads) as children of the entity. So they sort by `translation.z` like everything
else (a bar's fill is 0.01 in front of its back), they count in `FrameStats::sprites`
and `quads`, and despawning the entity removes them.

## 3. Corners, edges and the safe area

The screen is 640 pixels wide and 512 high on a PAL console, 448 on an NTSC one, with
(0, 0) at its centre. A TV with a picture tube does not show all of that: the outermost
part is behind the edge of the tube (overscan), more on some sets than others. So a
score should be neither at `y = 240` (off the top of an NTSC picture) nor right in the
corner. An `Anchor` says where a thing belongs and the plugin puts it there:

```rust
use bevy_ps2::{Align, Anchor, TextStyle, VAlign};

// The score: its top right corner in the top right corner of the safe area.
commands.spawn((
    Text::new("0", 2, WHITE),
    TextStyle { align: Align::Right, valign: VAlign::Top, ..Default::default() },
    Anchor::TOP_RIGHT,
));
// A panel along the bottom, 8 pixels up from the safe area's edge.
commands.spawn((NineSlice::new(panel, 4, Vec2::new(560.0, 100.0)), Anchor::BOTTOM.offset(0.0, 8.0)));
```

- There are nine places: `TOP_LEFT`, `TOP`, `TOP_RIGHT`, `LEFT`, `CENTRE`, `RIGHT`,
  `BOTTOM_LEFT`, `BOTTOM`, `BOTTOM_RIGHT`.
- **The entity's edge is lined up, not its middle.** A quad, sprite, panel, bar or text
  at `TOP_RIGHT` has its top right corner there, whatever its size, and stays there
  when the score grows a digit. An entity that draws nothing itself (a `Menu`, an
  empty parent) is a point.
- `.offset(x, y)` moves it from there, +x right and +y up as everywhere.
- `.edge()` measures from the real edge of the picture instead: for a background or a
  bar across the whole screen.
- The plugin sets the `Transform`'s x and y every frame and leaves z, the layer, to
  you. An anchored entity ignores the 2D camera (`Parallax::FIXED` comes with it).
- Anchors are for entities without a parent. Things *on* an anchored panel are its
  children, placed from the panel's middle; give those `Parallax::FIXED` yourself if
  the game moves `Camera2d`.

**The safe area** is the resource `SafeArea { x, y }`: the pixels to keep clear at the
left and right, and at the top and bottom. The default is 32 and 24, a twentieth of
the picture on each side, which nearly every tube TV shows (broadcasters call it
*action safe*). Twice that, 64 and 48 (*title safe*), is the cautious choice for text
that must be read on every set; a flat screen shows everything. A game can offer it as
an option, and everything anchored moves at once:

```rust
fn widen(mut safe: ResMut<SafeArea>) {
    *safe = SafeArea { x: 48.0, y: 36.0 };
}
```

Nothing is clipped to the safe area: it only says where anchors are. Backgrounds should
fill the whole screen.

On a wide screen ([`Aspect::Wide`](display.md#4-a-wide-screen)) the frame buffer is the
same 640 pixels across, so anchors and the safe area work unchanged: a corner is still
a corner. What is anchored looks a third wider there, as everything 2D does.

## 4. A fade between screens

```rust
use bevy_ps2::{Fade, FadeCovered, FadeFinished};

fn leave_title(mut fade: ResMut<Fade>) {
    fade.start(Color(0, 0, 0), 0.5);      // half a second to black, half a second back
}

fn swap(mut covered: MessageReader<FadeCovered>, mut next: ResMut<NextState<Screen>>) {
    if covered.read().next().is_some() {
        next.set(Screen::Game);           // nobody sees the change
    }
}
```

- `FadeCovered` is sent when the frame on the TV shows nothing but the colour. Change
  the state, despawn the old level, load the new one. The screen stays covered for that
  frame and the next, and for as long as a load takes: the time the covered frames took
  is not counted, so the way back is as smooth after three seconds of loading as after
  none.
- `FadeFinished` is sent when the screen is clear again.
- For a change spread over several frames, `fade.cover(color, seconds)` fades out and
  stays; `fade.uncover(seconds)` clears the screen when the game is ready.
- `fade.active()` and `fade.covered()` say where it is; a game usually ignores the
  controller while a fade is `active()`.
- It runs on real time, so it works while the game's clock is paused.

The graphics chip's plain rectangles cannot be see-through, so the fade is a sprite the
size of the screen showing an 8 by 8 white texture (the smallest piece of video memory
there is, taken the first time a fade starts) in the fade's colour. It is drawn at
`translation.z = Fade::Z` (1000), in front of everything below that, and exists only
while a fade runs. What must show while the screen is covered (a loading screen, the
autosave's notice) is given a `z` above `Fade::Z`. While it does, the chip blends every pixel of the screen once more
each frame; on PC and web that is free, on a console it is the cost of one more
full-screen sprite.

## 5. Pause

Pausing is Bevy's own: a *state* that the game's systems are tied to, and the clock.
`bevy_state` is not part of the engine's dependencies; a game that wants it adds it:

```toml
bevy_state = { version = "0.20", default-features = false, features = ["bevy_app", "critical-section"] }
```

```rust
use bevy_state::prelude::*;
use bevy_time::{Time, Virtual};

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen { #[default] Title, Game, Paused }

app.add_plugins((Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin))
    .init_state::<Screen>()
    .add_systems(OnEnter(Screen::Paused), open_pause_menu)
    .add_systems(OnExit(Screen::Paused), resume_clock)
    // The game's systems run on the game screen only; the menus' always.
    .add_systems(Update, (play, enemies, physics).run_if(in_state(Screen::Game)))
    .add_systems(Update, menus);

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
            menu.spawn(MenuItem::button("QUIT"));
        });
}

fn resume_clock(mut clock: ResMut<Time<Virtual>>) {
    clock.unpause();
}
```

Three things do the work:

- `run_if(in_state(Screen::Game))` stops the game's own systems. The game's entities
  stay where they are and are still drawn, behind the pause menu.
- `Time<Virtual>::pause()` stops the game's clock. That is what stops everything the
  engine moves by itself: [tweens, delays and cooldowns](time.md), sprite animations,
  scene animations, and `FixedUpdate`. `Time::delta_secs()` is 0 while it is paused.
- The kit does not stop: menus, the fade and text boxes run on `Time<Real>`.
  `DespawnOnExit(Screen::Paused)` removes the pause menu when the state is left.

A game without `bevy_state` can do the same with a resource of its own
(`struct Paused(bool)` and `run_if(|paused: Res<Paused>| !paused.0)`); the state is
worth its size when there are several screens, each with things to spawn and remove.
That size: `examples/menu` with `bevy_state` takes 2490 KiB of the 4096 KiB a console
program may have, where a 2D game of similar size without it takes 2228 KiB (measured
on the console build when `examples/menu` still drew its menus by hand). This is why it stays a
dependency of the games that want it and is not part of `Ps2Plugin`.

## 6. A text box

Text that is typed out letter by letter, a page at a time:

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

- The `TextStyle`'s `wrap` is the box's width. The text is broken into lines there,
  between words, and into pages of as many lines as the box was given. A word is typed
  on the line it will end on, so nothing jumps.
- **✕** (the confirm button of `UiInput`) shows the rest of a page that is still being
  typed. On a complete page it turns to the next, and on the last it sends
  `TextBoxFinished`; the box keeps showing its last page until the game despawns it or
  gives it more to say with `text_box.say("…")`.
- While a page waits, the prompt blinks under the box's bottom right corner, in the
  text's size, colour and font. Without `.prompt(..)` there is none; `waiting()` says
  when to show a sign of your own.
- A speed of 0 shows each page at once. `active = false` makes it ignore the button.
- Put the box on a panel by making it the panel's child, as `examples/screens` does:
  the panel is anchored to the bottom of the safe area and the box is placed from the
  panel's middle. With a font of your own (`TextStyle::font`) the prompt can be a
  picture of the button.
- A text box and a menu both listen to confirm: set the menu's `active` to false while
  a box is open over it.

## What is not there

- No pointer and no touch: the kit is for a d-pad. No scroll bars, text entry, tabs or
  nested layout; a screen is a handful of anchored things.
- A list hides rows by emptying their text, so only text items scroll.
- `Bar` is horizontal and has no frame of its own; a `NineSlice` cannot yet be filled
  part of the way.
- An `Anchor` on a child entity is not supported.
- The fade is a plain colour; there are no wipes or cross-fades between two pictures.
- Not run on a console yet; see the [roadmap](ROADMAP.md).

## The features of this chapter, one by one

### Menus

#### What it is

A menu worked with the d-pad: a list or a grid of buttons, toggles and sliders, with a
focus that moves, values that change with left and right, and lists that scroll. The
engine writes the items' text and sends a message when something is chosen, changed or
backed out of.

#### Turn it on

Add [`UiPlugin`](reference.md#uiplugin) beside `Ps2Plugin`. It is a plugin of its
own, so that a game without menus does not carry the code. Then spawn a
[`Menu`](reference.md#menu) with [`MenuItem`](reference.md#menuitem) children.

#### Smallest example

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

#### Settings and defaults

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
| `UiInput::actions` | `None` | Three [actions](input/more.md#an-action-map) read instead of the buttons |

#### Blender properties

None: this is set in code.

#### Example program

- [`screens`](#the-screens-example): a title menu, options with a toggle, a slider
  and a list of levels that scrolls.
- [`menu`](#the-menu-example): title, options, game and pause as Bevy states.
- [`gleamway`](examples/gleamway.md): title, options that are kept, and pause menus.

#### Used in

Every example in which `Menu`, `MenuItem`, `MenuStyle`, `UiInput`, `MenuChosen`,
`MenuChanged` or `MenuBack` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Menu` at `examples/gleamway/src/demo.rs` line 344; `MenuItem` at `examples/gleamway/src/lib.rs` line 499; `MenuChosen` at `examples/gleamway/src/demo.rs` line 342; `MenuChanged` at `examples/gleamway/src/lib.rs` line 612; `MenuBack` at line 614 |  |
| [`menu`](#the-menu-example) | `Menu` at `examples/menu/src/lib.rs` line 196; `MenuItem` at line 178; `MenuStyle` at line 187; `MenuChosen` at line 313; `MenuChanged` at line 314; `MenuBack` at line 315 |  |
| [`screens`](#the-screens-example) | `Menu` at `examples/screens/src/lib.rs` line 390; `MenuItem` at line 392; `MenuChosen` at line 611; `MenuChanged` at line 612; `MenuBack` at line 613 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- One text per item, rewritten only when it changes. A screen has room for about a
  dozen rows.
- For a d-pad: no pointer, no touch, no scroll bars, text entry, tabs or nested layout.
- A list hides rows by emptying their text, so only text items scroll.
- Every menu with `active: true` listens: set it to false on the one that should wait.

#### Guide and reference

- Guide: [Menus, HUDs and screens: 1. A menu](#1-a-menu)
- Reference: [`Menu`](reference.md#menu), [`MenuItem`](reference.md#menuitem),
  [`MenuStyle`](reference.md#menustyle), [`UiInput`](reference.md#uiinput),
  [`MenuChosen`](reference.md#menuchosen), [`MenuChanged`](reference.md#menuchanged),
  [`MenuBack`](reference.md#menuback)
- Related features: [Pause](#pause), [Anchors and the TV's safe area](#anchors-and-the-tvs-safe-area),
  [An action map](input/more.md#an-action-map), [Text](2d/text.md#text)

### Panels, bars and icons

#### What it is

The pieces of a HUD. A panel is a small picture stretched to any size without its
corners being stretched with it. A bar is a meter that fills from the left. An icon is
a sprite from a sheet, which needs nothing new.

#### Turn it on

Add [`UiPlugin`](reference.md#uiplugin) beside `Ps2Plugin`, then spawn a
[`NineSlice`](reference.md#nineslice) or a [`Bar`](reference.md#bar). Without
the plugin the components do nothing.

#### Smallest example

```rust
let panel = display.load_image_asset("panel.qoi")?;
commands.spawn((
    // Corners of 4 texels; the panel is 300 by 120 pixels on screen.
    NineSlice::new(panel, 4, Vec2::new(300.0, 120.0)),
    Transform::from_xyz(0.0, -150.0, 5.0),
));

commands.spawn((
    Health,
    Bar::new(Vec2::new(140.0, 12.0), Color(220, 60, 70), Color(60, 20, 40)),   // fill, back
    Transform::from_xyz(-200.0, 200.0, 5.0),
));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `NineSlice::new(texture, border, size)` | | `border`: texels from each side that are corner and edge; `size`: pixels on screen |
| `.scale(n)` | 1 | Screen pixels a texel of the corners and edges |
| `.region((left, top, right, bottom))` | `None` (all) | The picture's part of a larger texture |
| `tint`, `opacity` | | As for a sprite; the panel is redrawn when they change |
| `Bar::new(size, fill, back)` | | Size in pixels, the filled colour, the empty colour |
| `Bar::value` | 1.0 | 0 to 1. Write it only when it differs: a write redraws the bar |
| `Bar::back` | | `None` draws only the filled part |
| `sheet.sprite(n, size)` | | An icon: an ordinary sprite from a sheet |

#### Blender properties

None: this is set in code.

#### Example program

- [`screens`](#the-screens-example): a panel with an icon and a health bar at the top
  left of a HUD.
- [`gleamway`](examples/gleamway.md): the HUD of a whole game.

#### Used in

Every example in which `NineSlice` or `Bar` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`display`](display.md#the-display-example) | `Bar` at `examples/display/src/lib.rs` line 55 |  |
| [`gleamway`](examples/gleamway.md) | `NineSlice` at `examples/gleamway/src/demo.rs` line 350; `Bar` at line 352 |  |
| [`levels`](levels/example.md#the-levels-example) | `Bar` at `examples/levels/src/lib.rs` line 104 |  |
| [`screens`](#the-screens-example) | `NineSlice` at `examples/screens/src/lib.rs` line 177; `Bar` at line 491 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A panel is nine child sprites and a bar two child quads. They sort by
  `translation.z` like everything else and count in `FrameStats::sprites` and `quads`.
- Both are centred on their entity. A panel smaller than two corners gets smaller
  corners.
- A bar is horizontal, fills in whole pixels, and has no frame of its own: put it on a
  panel as the panel's child, a little in front.
- A `NineSlice` cannot be filled part of the way.

#### Guide and reference

- Guide: [Menus, HUDs and screens: 2. Panels, bars and icons](#2-panels-bars-and-icons)
- Reference: [`NineSlice`](reference.md#nineslice), [`Bar`](reference.md#bar),
  [`UiPlugin`](reference.md#uiplugin)
- Related features: [Anchors and the TV's safe area](#anchors-and-the-tvs-safe-area),
  [Sprites](2d.md#sprites), [Sprite sheets and animation](2d/sheets-and-tiles.md#sprite-sheets-and-animation),
  [Rectangles](2d.md#rectangles)

### Anchors and the TV's safe area

#### What it is

A TV with a picture tube hides the outermost part of the picture, and a PAL picture is
taller than an NTSC one. An `Anchor` says where a thing belongs (a corner, an edge, the
centre) and the engine puts it there every frame, inside the safe area, on both.

#### Turn it on

Add [`UiPlugin`](reference.md#uiplugin) beside `Ps2Plugin`, then put an
[`Anchor`](reference.md#anchor) on an entity without a parent. The plugin adds the
[`SafeArea`](reference.md#safearea) resource.

#### Smallest example

```rust
// The score: its top right corner in the top right corner of the safe area.
commands.spawn((
    Text::new("0", 2, WHITE),
    TextStyle { align: Align::Right, valign: VAlign::Top, ..Default::default() },
    Anchor::TOP_RIGHT,
));

fn widen(mut safe: ResMut<SafeArea>) {
    *safe = SafeArea { x: 48.0, y: 36.0 };
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Anchor::TOP_LEFT`, `TOP`, `TOP_RIGHT`, `LEFT`, `CENTRE`, `RIGHT`, `BOTTOM_LEFT`, `BOTTOM`, `BOTTOM_RIGHT` | | The nine places; or `Anchor::new(Align, VAlign)` |
| `.offset(x, y)` | (0, 0) | Pixels from there, +x right and +y up |
| `.edge()` | inside the safe area | Measures from the real edge of the picture: for a background |
| `SafeArea { x, y }` | 32 and 24 | Pixels kept clear at the left and right, and at the top and bottom |

#### Blender properties

None: this is set in code.

#### Example program

- [`screens`](#the-screens-example): a HUD in three corners with no coordinates
  worked out by hand, on PAL and NTSC alike.
- [`gleamway`](examples/gleamway.md): the HUD and the menus of a whole game.

#### Used in

Every example in which `Anchor` or `SafeArea` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Anchor` at `examples/gleamway/src/lib.rs` line 435; `SafeArea` at `examples/gleamway/src/demo.rs` line 340 |  |
| [`screens`](#the-screens-example) | `Anchor` at `examples/screens/src/lib.rs` line 373; `SafeArea` at line 895 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A few instructions per anchored entity per frame (an estimate, not measured).
- The entity's edge is lined up, not its middle, for a quad, sprite, panel, bar or
  text. Anything else (a `Menu`, an empty parent) is a point.
- The plugin sets the `Transform`'s x and y and leaves z to the game. An anchored
  entity ignores the 2D camera.
- An `Anchor` on a child entity is not supported.
- Nothing is clipped to the safe area: it only says where anchors are.
- 64 and 48 is the cautious choice for text that must be read on every set.

#### Guide and reference

- Guide: [Menus, HUDs and screens: 3. Corners, edges and the safe area](#3-corners-edges-and-the-safe-area)
- Reference: [`Anchor`](reference.md#anchor), [`SafeArea`](reference.md#safearea),
  [`UiPlugin`](reference.md#uiplugin)
- Related features: [Panels, bars and icons](#panels-bars-and-icons), [Menus](#menus),
  [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169), [Text](2d/text.md#text)

### Fades between screens

#### What it is

The whole screen fades to a colour and back. At the moment it is covered the engine
sends a message, and the game swaps what is behind: a state, a level. Nobody sees the
change.

#### Turn it on

Add [`UiPlugin`](reference.md#uiplugin) beside `Ps2Plugin`; it adds the
[`Fade`](reference.md#fade) resource. The fade's sprite and its small texture exist
only once a fade has started.

#### Smallest example

```rust
use bevy_ps2::{Fade, FadeCovered, FadeFinished};

fn leave_title(mut fade: ResMut<Fade>) {
    fade.start(Color(0, 0, 0), 0.5);      // half a second to black, half a second back
}

fn swap(mut covered: MessageReader<FadeCovered>, mut next: ResMut<NextState<Screen>>) {
    if covered.read().next().is_some() {
        next.set(Screen::Game);           // nobody sees the change
    }
}
```

#### Settings and defaults

There are no defaults: every call takes its colour and its time.

| Call | Default | What it is |
|---|---|---|
| `start(color, seconds)` | | Out in `seconds`, [`FadeCovered`](reference.md#fadecovered), back in `seconds`, [`FadeFinished`](reference.md#fadefinished) |
| `cover(color, seconds)` | | Fades out and stays covered |
| `uncover(seconds)` | | Clears the screen after `cover`, when the game is ready |
| `active()`, `covered()` | `false` | From the start of a fade to its end; while nothing of the game can be seen |
| `opacity()` | 0 | 0 to 255 |
| `Fade::Z` | 1000 | The fade's `translation.z`: what must show over it needs a higher one |

#### Blender properties

None: this is set in code.

#### Example program

- [`screens`](#the-screens-example): going into the game and back to the title screen
  fades to a colour and back.
- [`gleamway`](examples/gleamway.md): a level change behind a fade, with a loading
  screen in front of it.

#### Used in

Every example in which `Fade`, `FadeCovered` or `FadeFinished` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Fade` at `examples/gleamway/src/demo.rs` line 533; `FadeCovered` at `examples/gleamway/src/lib.rs` line 670 |  |
| [`screens`](#the-screens-example) | `Fade` at `examples/screens/src/lib.rs` line 620; `FadeCovered` at line 700; `FadeFinished` at line 701 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- While it runs: one blended sprite the size of the screen, showing an 8 by 8 white
  texture taken from video memory the first time a fade starts.
- It runs on real time, so it works while the game's clock is paused. The time the
  covered frames took is not counted.
- A plain colour only: no wipes, no cross-fade between two pictures.
- The engine does not stop the controller during a fade: a game usually ignores it
  while `active()`.

#### Guide and reference

- Guide: [Menus, HUDs and screens: 4. A fade between screens](#4-a-fade-between-screens)
- Reference: [`Fade`](reference.md#fade), [`FadeCovered`](reference.md#fadecovered),
  [`FadeFinished`](reference.md#fadefinished)
- Related features: [A loading screen](levels.md#a-loading-screen),
  [Switching and unloading levels](levels.md#switching-and-unloading-levels), [Pause](#pause)

### Pause

#### What it is

Pausing is Bevy's own: a state that the game's systems are tied to, and the game's
clock. While the clock stands still, everything the engine moves by itself stops, and
the menus, the fade and text boxes carry on.

#### Turn it on

Call `pause()` on Bevy's `Time<Virtual>`. For screens as states, a game adds
`bevy_state` to its own `Cargo.toml`: it is not part of the engine's dependencies.

```toml
bevy_state = { version = "0.20", default-features = false, features = ["bevy_app", "critical-section"] }
```

#### Smallest example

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

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Time<Virtual>::pause()`, `unpause()` | running | Stops the game's clock: tweens, delays, cooldowns, sprite and scene animations, `FixedUpdate` |
| `run_if(in_state(Screen::Game))` | | Stops the game's own systems; its entities stay and are still drawn |
| `DespawnOnExit(Screen::Paused)` | | Removes the pause menu when the state is left |
| A resource of the game's own | | `struct Paused(bool)` does the same without `bevy_state` |

#### Blender properties

None: this is set in code.

#### Example program

- [`screens`](#the-screens-example): START pauses; the game's systems do not run and
  its clock stands still while the pause menu works.
- [`menu`](#the-menu-example): a pause screen as a Bevy state.
- [`gleamway`](examples/gleamway.md): a pause menu in a whole game.

#### Used in

Every example in which `Paused` or `.pause` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Paused` at `examples/gleamway/src/demo.rs` line 322; `.pause` at `examples/gleamway/src/lib.rs` line 826 |  |
| [`menu`](#the-menu-example) | `Paused` at `examples/menu/src/lib.rs` line 66 |  |
| [`screens`](#the-screens-example) | `Paused` at `examples/screens/src/lib.rs` line 142; `.pause` at line 540 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet** with the menus of
  `UiPlugin`. `menu` ran on a console when it still drew its menus by hand.
- `bevy_state` has a size: `menu` with it took 2490 KiB of the 4096 KiB a console
  program may have, where a 2D game of similar size without it took 2228 KiB.
- `Time::delta_secs()` is 0 while the clock is paused.
- The engine has no pause button of its own: which button pauses is the game's.

#### Guide and reference

- Guide: [Menus, HUDs and screens: 5. Pause](#5-pause)
- Reference: [`UiPlugin`](reference.md#uiplugin), [`Menu`](reference.md#menu)
- Related features: [Menus](#menus), [Timers, delays and cooldowns](time.md#timers-delays-and-cooldowns),
  [Tweens](time.md#tweens), [Fades between screens](#fades-between-screens)

### A text box that types

#### What it is

Text that is typed out letter by letter, a page at a time, as in a conversation. The
confirm button shows the rest of a page, turns to the next, and after the last page
the engine sends a message.

#### Turn it on

Add [`UiPlugin`](reference.md#uiplugin) beside `Ps2Plugin`, then spawn a
[`TextBox`](reference.md#textbox) beside a `Text` and a `TextStyle` whose `wrap` is
the box's width.

#### Smallest example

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

#### Settings and defaults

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

#### Blender properties

None: this is set in code.

#### Example program

- [`screens`](#the-screens-example): ✕ in the game opens a box on a panel that types
  two pages of text.
- [`gleamway`](examples/gleamway.md): a text box in a whole game.

#### Used in

Every example in which `TextBox`, `TextBoxFinished` or `UiInput` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `TextBox` at `examples/gleamway/src/demo.rs` line 345; `TextBoxFinished` at `examples/gleamway/src/lib.rs` line 796 |  |
| [`screens`](#the-screens-example) | `TextBox` at `examples/screens/src/lib.rs` line 587; `TextBoxFinished` at line 734 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- One text, rewritten once per new letter.
- The text is broken into lines between words. A word is typed on the line it will end
  on, so nothing jumps.
- The box keeps showing its last page until the game despawns it.
- A text box and a menu both listen to confirm: set the menu's `active` to false while
  a box is open over it.
- No text entry, and no picture of who is speaking: that is the game's to draw.

#### Guide and reference

- Guide: [Menus, HUDs and screens: 6. A text box](#6-a-text-box)
- Reference: [`TextBox`](reference.md#textbox),
  [`TextBoxFinished`](reference.md#textboxfinished), [`UiInput`](reference.md#uiinput)
- Related features: [Text](2d/text.md#text), [Fonts from a picture](2d/text.md#fonts-from-a-picture),
  [Panels, bars and icons](#panels-bars-and-icons), [Menus](#menus)

## The examples of this chapter

### The `menu` example

#### What it shows

Which screen the game is on is a Bevy state: a title screen, an options screen, a game and
a pause screen, with the menus of `UiPlugin`.

#### Picture

![The example menu on screen](images/examples/menu.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc menu --run` |
| In a browser | `./x web menu --run` |
| On a console | `./x ps2 menu --release --run` |
| Its checks | `./x pc menu --test`, `./x web menu --test`, `./x ps2 menu --release --test` |

#### Controls

D-pad or left stick: move and change values. Cross: choose. Triangle or Circle: back.
START: pause. In a test and on a console a recording plays the first seconds.

#### What it checks

6 checks (`./x pc menu --test`); the program prints each with `ok` or `FAIL`:

- the script passed through every screen in order
- it ends on the title screen
- left and right changed the options
- a closed screen leaves nothing behind
- the cursor's line is marked
- quitting to the title screen ended the game

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 263 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 183 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 381 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 103 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 349; `GamepadButton` at line 358 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 169 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 163; `self_play` at line 143 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 392 |
| [Menus](#menus) | `Menu` at `src/lib.rs` line 196; `MenuItem` at line 178; `MenuStyle` at line 187; `MenuChosen` at line 313; `MenuChanged` at line 314; `MenuBack` at line 315 |
| [Pause](#pause) | `Paused` at `src/lib.rs` line 66 |
- **Engine types:** [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Controllers`](reference.md#controllers),
  [`FrameStats`](reference.md#framestats), [`Menu`](reference.md#menu),
  [`MenuBack`](reference.md#menuback), [`MenuChanged`](reference.md#menuchanged),
  [`MenuChosen`](reference.md#menuchosen), [`MenuItem`](reference.md#menuitem),
  [`MenuStyle`](reference.md#menustyle), [`Port`](reference.md#port),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Recording`](reference.md#recording), [`Text`](reference.md#text),
  [`UiPlugin`](reference.md#uiplugin). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console since its menus moved to `UiPlugin`.

#### Files

`examples/menu/src/lib.rs`.

#### See also

- Guide: [A menu](#1-a-menu)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `screens` example

#### What it shows

The menu and HUD kit (`UiPlugin`): a title menu, options with a toggle, a slider and a
scrolling list, a HUD anchored inside the safe area with a panel and a health bar, pause,
a text box that types, and fades between screens.

#### Picture

![The example screens on screen](images/examples/screens.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc screens --run` |
| In a browser | `./x web screens --run` |
| On a console | `./x ps2 screens --release --run` |
| Its checks | `./x pc screens --test`, `./x web screens --test`, `./x ps2 screens --release --test` |

#### Controls

D-pad or left stick: move and change values. Cross: confirm, and in the game open the text
box. Triangle or Circle: back. START: pause. In a test and on a console a recording plays
the first seconds.

#### What it checks

19 checks in a run on a PC (`./x pc screens --test`); the program prints each with `ok` or
`FAIL`:

- the script passed through every screen in order
- every choice, change and step back was reported, in order
- the toggle, the slider and the list set the options
- a held direction repeated after a delay: three steps in 0.6 s
- the list scrolled to keep the focus in view: three of eight levels shown
- it ends on the title screen with the focus on PLAY
- a closed screen, the game and the fade leave nothing behind
- the game stood still while it was paused, and its clock too
- the panel is in the top left corner of the safe area
- the score ends in the top right corner of the safe area
- nine-slice: the four corner texels are empty
- nine-slice: each corner shows its own corner of the picture
- nine-slice: the edge between two corners is stretched, the middle filled
- the bar is filled as far as the health says, to the pixel
- the icon is a frame of the sheet
- the fade covered the whole screen in its colour, twice
- the screen was swapped only once it was covered
- the text box broke the text into two pages of three lines
- it typed letter by letter, and the prompt blinked while the page waited

The source has 20 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 465 |
| [Sprite sheets and animation](2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 178 |
| [A scrolling 2D camera and parallax](2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) | `Parallax` at `src/lib.rs` line 485 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 372; `TextStyle` at line 501; `Align` at line 502; `VAlign` at line 503 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 267 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 816 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 770; `GamepadButton` at line 310 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 365 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 310; `self_play` at line 279 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 907 |
| [Menus](#menus) | `Menu` at `src/lib.rs` line 390; `MenuItem` at line 392; `MenuChosen` at line 611; `MenuChanged` at line 612; `MenuBack` at line 613 |
| [Panels, bars and icons](#panels-bars-and-icons) | `NineSlice` at `src/lib.rs` line 177; `Bar` at line 491 |
| [Anchors and the TV's safe area](#anchors-and-the-tvs-safe-area) | `Anchor` at `src/lib.rs` line 373; `SafeArea` at line 895 |
| [Fades between screens](#fades-between-screens) | `Fade` at `src/lib.rs` line 620; `FadeCovered` at line 700; `FadeFinished` at line 701 |
| [Pause](#pause) | `Paused` at `src/lib.rs` line 142; `.pause` at line 540 |
| [A text box that types](#a-text-box-that-types) | `TextBox` at `src/lib.rs` line 587; `TextBoxFinished` at line 734 |
- **Engine types:** [`Align`](reference.md#align), [`Anchor`](reference.md#anchor),
  [`Bar`](reference.md#bar), [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Controllers`](reference.md#controllers),
  [`Display`](reference.md#display), [`Fade`](reference.md#fade),
  [`FadeCovered`](reference.md#fadecovered),
  [`FadeFinished`](reference.md#fadefinished),
  [`FrameStats`](reference.md#framestats), [`Menu`](reference.md#menu),
  [`MenuBack`](reference.md#menuback), [`MenuChanged`](reference.md#menuchanged),
  [`MenuChosen`](reference.md#menuchosen), [`MenuItem`](reference.md#menuitem),
  [`NineSlice`](reference.md#nineslice), [`Parallax`](reference.md#parallax),
  [`Port`](reference.md#port), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad), [`Recording`](reference.md#recording),
  [`SafeArea`](reference.md#safearea), [`SpriteSheet`](reference.md#spritesheet),
  [`Text`](reference.md#text), [`TextBox`](reference.md#textbox),
  [`TextBoxFinished`](reference.md#textboxfinished),
  [`TextStyle`](reference.md#textstyle), [`UiPlugin`](reference.md#uiplugin),
  [`VAlign`](reference.md#valign). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/screens/src/lib.rs`.

#### See also

- Guide: [Menus, HUDs and screens](ui.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
