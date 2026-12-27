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

For buttons the player can change, hand the menus three [actions](input.md#an-action-map)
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
`sheet.sprite(3, Vec2::splat(16.0))` ([sprite sheets](2d.md#2-pictures-from-a-sheet)).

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
(What a state is, when it changes, and a pause that is a sub-state of the game so that
it does not end the round: [States](lifecycle/states.md) and
[Sub-states and pausing](lifecycle/pause.md).)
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
