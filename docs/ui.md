# Menus, HUDs and screens

Nearly every game needs the same few things around the game itself: a title menu, an
options screen, a pause screen, a score in a corner, a health bar, a box that types out
what somebody says, and a fade from one screen to the next. This chapter is the small
kit the engine has for them. It is a kit for a controller's d-pad, not a layout engine:
a menu is a list (or a grid) of items, a panel is one small picture stretched, and
everything else is the rectangles, sprites and text of [2D games](2d.md).

A **HUD** (head-up display) is what is drawn over the game while it is played: the
score, the health, the name of the level.

![An options screen: MUSIC OFF, VOLUME 8, LEVEL with the focus on it, BACK; beside them a framed box with three level names](images/examples/screens.png)
*`examples/screens`: the options menu with a toggle and a slider, and a list of eight
levels in a panel that shows three of them.*

Two examples go with this chapter. `examples/menu` is the small one: four screens and
their menus, nothing else. `examples/screens` uses the whole kit and is the place to
copy from:

```sh
./x pc screens --run        # or: ./x web screens --run, ./x ps2 screens --release --run
```

**Built for the console, not run on one yet.** Everything in this chapter passes its
checks on a PC and in a browser (`examples/screens`, 19 checks; `examples/menu`, 6
checks; and the engine's unit tests) and compiles for the console. Nothing here has been
started or timed on a PlayStation 2.

## In this chapter

| Want | Add | Part |
|---|---|---|
| The kit at all | [`UiPlugin`](reference.md#uiplugin) | [Adding the plugin](#adding-the-plugin) |
| A menu: buttons, toggles, sliders, a list that scrolls | [`Menu`](reference.md#menu), [`MenuItem`](reference.md#menuitem) | [Menus](#menus) |
| A panel of any size from a small picture; a health bar | [`NineSlice`](reference.md#nineslice), [`Bar`](reference.md#bar) | [Panels, bars and icons](ui/hud.md#panels-bars-and-icons) |
| A place in a corner, on every television | [`Anchor`](reference.md#anchor), [`SafeArea`](reference.md#safearea) | [Anchors and the TV's safe area](ui/hud.md#anchors-and-the-tvs-safe-area) |
| A fade from one screen to the next | [`Fade`](reference.md#fade) | [Fades between screens](ui/screens.md#fades-between-screens) |
| A pause screen | Bevy's states and clock | [Pause](ui/screens.md#pause) |
| Text typed out, a page at a time | [`TextBox`](reference.md#textbox) | [A text box that types](ui/screens.md#a-text-box-that-types) |

[The `menu` example](#the-menu-example) and [the `screens` example](ui/screens.md#the-screens-example)
are each walked through from the first line to the last check. The chapter ends with
[what is not there](#what-is-not-there).

How text itself is laid out (sizes, lines, wrapping, fonts of your own) is in
[Text](2d/text.md) and is not repeated here.

## Adding the plugin

The kit is a plugin of its own, so that a game without menus does not carry its code. A
**plugin** is a bundle of systems and resources that an `App` is given in one line.
Both examples add it beside the engine's own plugin:

From `examples/screens/src/lib.rs`, lines 266-267:

```rust
    App::new()
        .add_plugins((Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin))
```

`Ps2Plugin` is the engine, `UiPlugin` is this chapter, and the third is Bevy's states,
which the examples use to say which screen is open ([the `menu` example](#the-menu-example)
explains them). The kit itself does not need states.

What `UiPlugin` brings (`UiPlugin::build` in `crates/bevy_ps2/src/ui/mod.rs`):

- three resources: [`UiInput`](reference.md#uiinput) (which buttons work the menus),
  [`SafeArea`](reference.md#safearea) and [`Fade`](reference.md#fade);
- six messages: `MenuChosen`, `MenuChanged`, `MenuBack`, `FadeCovered`, `FadeFinished`
  and `TextBoxFinished`. A **message** is a small note one system leaves for others to
  read; the game reads these with a `MessageReader`;
- systems at two moments of every frame. In `PreUpdate`, before the game's own `Update`
  systems, the controller is read, menus and text boxes move on and the fade steps: so
  what the player did is known to the game in the same frame. In `PostUpdate`, after
  the game's systems, the texts of menus and boxes are written, panels and bars are
  laid out and anchored things are put in their places: so what the game spawned or
  changed shows at once.

Without `UiPlugin` the components of this chapter do nothing: a `Menu` is spawned and
nothing appears. With it and nothing on screen, it costs a handful of systems that find
nothing to do. Adding the plugin made a game that uses none of it 6 KB larger in the web
build (`quads`, 2912 to 2918 KB; from `CHANGELOG.md`).

## Menus

A menu worked with the d-pad: a list or a grid of buttons, toggles and sliders, with a
**focus** (the item the player is on) that moves, values that change with left and
right, and lists that scroll. You say what the items are; the engine places them,
writes their text, and sends a message when something is chosen, changed or backed out
of.

### The smallest menu

A menu is an entity with a [`Menu`](reference.md#menu); its items are its children,
each with a [`MenuItem`](reference.md#menuitem). This is the title menu of `screens`:

From `examples/screens/src/lib.rs`, lines 389-394:

```rust
    commands
        .spawn((here, Menu::list(40.0), Anchor::CENTRE))
        .with_children(|menu| {
            menu.spawn((Item::Play, MenuItem::button("PLAY")));
            menu.spawn((Item::Options, MenuItem::button("OPTIONS")));
        });
```

- `Menu::list(40.0)` is a list whose rows are 40 pixels apart. The first item is at the
  menu's own place and the others follow below it.
- `Anchor::CENTRE` puts that place at the centre of the screen
  ([anchors](ui/hud.md#anchors-and-the-tvs-safe-area)). A plain `Transform` does as well:
  `examples/menu` uses `Transform::from_xyz(0.0, 30.0, 2.0)`.
- `here` is `DespawnOnExit(Screen::Title)`: the menu goes when the title screen is left.
- `MenuItem::button("PLAY")` is an item to choose. `Item::Play` beside it is a component
  of the game's own (an `enum`), which says later *which* item was chosen.

That is a working menu. The plugin gives every item a `Text` and writes it: `PLAY`,
`OPTIONS`. The item with the focus is in another colour and marked: `* PLAY *`.

![The title screen of the menu example: SLOW DRIFT, PLAY marked with a star on each side, OPTIONS below](images/ui/menu-title.png)
*The title menu of `examples/menu`: the focus is on PLAY.*

What the controller does (`navigate` in `crates/bevy_ps2/src/ui/menu.rs`, `read` in
`crates/bevy_ps2/src/ui/mod.rs`):

| Controller | Keyboard | What happens |
|---|---|---|
| D-pad or left stick, up and down | arrow keys, W and S | The focus moves. Past the last item it goes round to the first |
| Held | held | A direction repeats: once at first, again after 0.4 s, then every 0.12 s |
| ✕ | Space | On a button: [`MenuChosen`](reference.md#menuchosen). On a toggle: it switches. On a slider: nothing |
| Left and right | arrow keys, A and D | A toggle switches; a slider moves by its step and stops at its ends. Both send [`MenuChanged`](reference.md#menuchanged) |
| △ or ○ | F or V | [`MenuBack`](reference.md#menuback) |

The left stick counts as a direction once it is pushed half way; the d-pad wins when
both are used.

### Toggles and sliders

The options menu of `screens` has one of each kind of item:

From `examples/screens/src/lib.rs`, lines 410-425:

```rust
    commands
        .spawn((
            here.clone(),
            OptionsMenu,
            Menu::list(40.0),
            Anchor::CENTRE.offset(-130.0, 50.0),
        ))
        .with_children(|menu| {
            menu.spawn((Item::Music, MenuItem::toggle("MUSIC", settings.music)));
            menu.spawn((
                Item::Volume,
                MenuItem::slider("VOLUME", settings.volume, 0, 10),
            ));
            menu.spawn((Item::Level, MenuItem::button("LEVEL")));
            menu.spawn((Item::Back, MenuItem::button("BACK")));
        });
```

`MenuItem::toggle("MUSIC", true)` is written `MUSIC < ON >`, and
`MenuItem::slider("VOLUME", 5, 0, 10)` (the value now, the least, the most) is written
`VOLUME < 5 >`. Both start from the game's own `Settings` resource, so the menu shows
what is set when it opens. A slider that should move faster takes a step:
`examples/gleamway` uses `MenuItem::slider(label, value as i32, 0, 10).step(2)`, five
presses from silent to full.

### Answering the messages

The menu changes nothing in the game by itself. It sends messages, and a system of the
game answers them. This is all of it in `examples/menu`:

From `examples/menu/src/lib.rs`, lines 312-344:

```rust
fn choose(
    mut chosen: MessageReader<MenuChosen>,
    mut changed: MessageReader<MenuChanged>,
    mut back: MessageReader<MenuBack>,
    items: Query<&Item>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut settings: ResMut<Settings>,
) {
    for message in changed.read() {
        match items.get(message.item) {
            Ok(Item::Volume) => settings.volume = message.value as u32,
            Ok(Item::Trail) => settings.trail = message.value == 1,
            _ => {}
        }
    }
    for message in chosen.read() {
        match items.get(message.item) {
            Ok(Item::Play | Item::Resume) => next.set(Screen::Game),
            Ok(Item::Options) => next.set(Screen::Options),
            Ok(Item::Back | Item::Quit) => next.set(Screen::Title),
            _ => {}
        }
    }
    // △ leaves a screen the way its last line would.
    for _ in back.read() {
        match screen.get() {
            Screen::Options => next.set(Screen::Title),
            Screen::Paused => next.set(Screen::Game),
            _ => {}
        }
    }
}
```

- Each message carries `item`, the entity of the item. `items.get(message.item)` looks
  up the game's own `Item` on it: that is how the system knows which line it was.
- `MenuChanged::value` is the new value: the number of a slider, 1 or 0 for a toggle.
- `MenuBack` names only the menu. What "back" means is the game's to say: here it
  depends on the screen that is open.
- `next.set(..)` asks Bevy to change the state, which closes one screen and opens
  another ([the `menu` example](#the-menu-example)).

The messages are sent in `PreUpdate`, so a system in `Update` reads them in the frame of
the press. Each message also has `index`, the item's place in the menu counted from 0,
which is enough for a list of save files or levels (`screens` does that for its list of
levels, below). A value can also be read from the item at any time
(`MenuItem::value()`, `is_on()`), and `Menu::focus` says, and sets, where the focus is.

### A list that scrolls, and two menus on one screen

A list can be longer than its box. `screens` shows eight levels three at a time:

From `examples/screens/src/lib.rs`, lines 433-442:

```rust
    let mut list = Menu::list(32.0).rows(3).no_wrap();
    list.active = false;
    list.focus = settings.level;
    commands
        .spawn((here, LevelList, list, Anchor::CENTRE.offset(170.0, 42.0)))
        .with_children(|menu| {
            for name in LEVELS {
                menu.spawn(MenuItem::button(name));
            }
        });
```

- `.rows(3)` shows three rows and scrolls to keep the focus in view. `Menu::scroll` is
  the first row shown; read it to draw "more above" arrows of your own. Rows out of
  view keep their entities; only their text is emptied.
- `.no_wrap()` makes the focus stop at the first and the last item.
- `list.focus = settings.level` opens the list on the level that is set.
- `list.active = false` is the important line. **Every menu with `active: true`
  listens to the controller.** This screen has two menus, so the list waits until LEVEL
  is chosen in the options menu. Then the game hands the controller over:

From `examples/screens/src/lib.rs`, lines 687-695:

```rust
    if let Some(to_list) = to_list {
        for (mut menu, _, options, list) in &mut all_menus {
            if options {
                menu.active = !to_list;
            } else if list {
                menu.active = to_list;
            }
        }
    }
```

A menu that is not active is still drawn, focus mark and all. The same switch is used
on a menu whose choice has started a [fade](ui/screens.md#fades-between-screens), and under an open
[text box](ui/screens.md#a-text-box-that-types), which listens to ✕ too.

**A grid.** `Menu::grid(4, Vec2::new(120.0, 40.0))` puts four items in a row, 120 pixels
apart, rows 40 pixels apart. Left and right then move the focus too, on items that have
no value to change. No example uses a grid yet; `move_focus` in
`crates/bevy_ps2/src/ui/menu.rs` and its unit tests are where its rules are.

### How the items look

`MenuStyle` is the look of a menu: the two colours, the marks round the focused item and
the size of the text. `examples/menu` sets all four:

From `examples/menu/src/lib.rs`, lines 187-203:

```rust
    let look = MenuStyle {
        scale: 2,
        plain: PLAIN,
        focused: BRIGHT,
        marks: ("* ", " *"),
    };
    commands
        .spawn((
            DespawnOnExit(screen),
            Menu::list(40.0).style(look),
            Transform::from_xyz(0.0, 30.0, 2.0),
        ))
        .with_children(|menu| {
            for (item, entry) in items {
                menu.spawn((*item, Line, entry.clone()));
            }
        });
```

The plugin owns three things of every item and writes them again whenever they differ:
the words and the colour of its `Text`, and the x and y of its `Transform`. Do not set
those by hand; set the menu instead. What it leaves to you:

- The **size and the font**. An item spawned with a `Text` of its own keeps that text's
  `scale`; a [`TextStyle`](2d/text.md#layout-with-textstyle) beside it gives it a font
  of your own, a shadow, or another alignment. An item without a `TextStyle` is centred
  on the menu's place.
- The **layer**: the item's `translation.z`, and the menu's.

### Other buttons

Which buttons mean *confirm* and *back* is the resource
[`UiInput`](reference.md#uiinput). These are its defaults:

From `crates/bevy_ps2/src/ui/mod.rs`, lines 111-123:

```rust
impl Default for UiInput {
    fn default() -> Self {
        UiInput {
            port: Port::ONE,
            confirm: GamepadButton::South,
            back: GamepadButton::North,
            also_back: Some(GamepadButton::East),
            actions: None,
            repeat_delay: 0.4,
            repeat_every: 0.12,
        }
    }
}
```

No example changes it, so there is no code to quote; a system that takes
`ResMut<UiInput>` sets the fields. For the Japanese convention (○ confirms, ✕ goes
back) set `confirm` to `GamepadButton::East`, `back` to `GamepadButton::South` and
`also_back` to `None`. `port` is whose controller works the menus.

For buttons the player can change, bind three [actions](input/more.md#an-action-map)
(a direction, confirm and back) and name them in `actions`, as a
[`UiActions`](reference.md#uiactions) with the fields `navigate`, `confirm` and `back`.
The buttons above, the d-pad and the stick are then not read at all: only the three
actions are.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Menu::list(row_height)`, `Menu::grid(columns, spacing)` | | A list, or items in rows |
| `.rows(n)` | 0 (all) | Rows shown at once; with more, the menu scrolls |
| `.no_wrap()` | wraps | Past the last item the focus stops instead of going round |
| `focus` | 0 | The item the focus is on; may be set |
| `active` | `true` | Whether the menu listens to the controller |
| `MenuStyle::scale` | 2 | The text size of an item without a `Text` |
| `MenuStyle::plain`, `focused` | `Color(150, 156, 200)`, `Color(255, 232, 150)` | The colours of an item, and of the one with the focus |
| `MenuStyle::marks` | `("* ", " *")` | Written before and after the item with the focus; `("", "")` for nothing |
| `MenuItem::slider(..).step(n)` | 1 | How far left and right move a slider |
| `UiInput::confirm` | `South` (✕) | The button that chooses |
| `UiInput::back`, `also_back` | `North` (△), `Some(East)` (○) | The buttons that go back |
| `UiInput::repeat_delay`, `repeat_every` | 0.4 s, 0.12 s | How a held direction repeats; a delay of 0 means never |
| `UiInput::actions` | `None` | Three actions read instead of the buttons |

### Try changing

In `examples/screens/src/lib.rs`, unless the row names `examples/menu/src/lib.rs`. Run
`./x pc screens --test` (or `menu`) after each; put the file back with
`git checkout examples/screens` (or `examples/menu`).

| Change | What you see | What the checks report |
|---|---|---|
| The title menu: `Menu::list(40.0)` → `Menu::list(40.0).no_wrap()` | Up on PLAY does nothing: the focus no longer goes round to OPTIONS. The recording's ✕ then starts the game where it meant to open the options | 10 of 19 fail, the first "the script passed through every screen in order" |
| `MenuItem::slider("VOLUME", settings.volume, 0, 10)` gets `.step(2)` | While right is held the volume goes 5, 7, 9, 10 and stops | "every choice, change and step back was reported, in order" and "the toggle, the slider and the list set the options" fail; "a held direction repeated after a delay: three steps in 0.6 s" still passes |
| In `setup`, add the parameter `mut input: ResMut<bevy_ps2::UiInput>` and the line `input.repeat_every = 0.06;` | A held direction repeats twice as fast: five steps in 0.6 s, and the volume reaches 10 | The same two fail, and "a held direction repeated after a delay: three steps in 0.6 s" |
| The list of levels: `.rows(3)` → `.rows(4)` | Four levels show; the fourth sits on the lower edge of the panel, which was made for three | "the list scrolled to keep the focus in view: three of eight levels shown" fails |
| Remove `list.active = false;` | Both menus listen from the start: down moves the focus in the list too, and ✕ on LEVEL also chooses a level | "every choice, change and step back was reported, in order", "the toggle, the slider and the list set the options" and "the list scrolled to keep the focus in view: three of eight levels shown" fail |
| The list of levels: remove `.no_wrap()` | By hand: down from SUMMIT goes round to MEADOW. The recording never goes that far | All 19 checks still pass |
| `examples/menu/src/lib.rs`: `marks: ("* ", " *")` → `marks: ("> ", "")` | `> PLAY` (the pictures below) | "the cursor's line is marked" fails: it looks for `* PLAY *` |
| `examples/menu/src/lib.rs`: `Menu::list(40.0).style(look)` → `Menu::list(60.0).style(look)`, and `scale: 2` → `scale: 3` | Larger letters, rows 60 pixels apart | All 6 checks still pass |

![The title screen of the menu example with PLAY marked by a star on each side](images/ui/menu-title.png)
![The same screen with PLAY marked by an arrow in front](images/ui/menu-marks.png)
*`examples/menu` as it is (above) and with `marks: ("> ", "")` (below).*

### Common mistakes

- **A menu is spawned and nothing shows**: `UiPlugin` is not added, or the items are
  not children of the menu's entity. An item is placed and written only as a child of a
  `Menu` (`show` in `crates/bevy_ps2/src/ui/menu.rs`).
- **One press moves two menus, or chooses twice**: two menus are `active`. Set `active`
  to false on the one that should wait.
- **✕ on a slider does nothing**: that is how it is; a slider changes with left and
  right only. ✕ switches a toggle and chooses a button.
- **An item set to its own x and y jumps back**: the plugin places items every frame.
  Change `Menu::spacing`, or the menu's own `Transform`.
- **The menu still answers during a fade or under a text box**: the kit does not stop
  the controller by itself. Set `active` to false, as `screens` does when PLAY is chosen.
- **`MenuBack` arrives twice**: it is sent once for every active menu, even one without
  items.

### Used in

Every example in which `Menu`, `MenuItem`, `MenuStyle`, `UiInput`, `MenuChosen`,
`MenuChanged` or `MenuBack` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Menu` at `examples/gleamway/src/demo.rs` line 344; `MenuItem` at `examples/gleamway/src/lib.rs` line 500; `MenuChosen` at `examples/gleamway/src/demo.rs` line 342; `MenuChanged` at `examples/gleamway/src/lib.rs` line 613; `MenuBack` at line 615 | The title menu (NEW GAME, CONTINUE, OPTIONS), three volume sliders that move two at a press, and the pause menu of a whole game |
| [`menu`](#the-menu-example) | `Menu` at `examples/menu/src/lib.rs` line 196; `MenuItem` at line 178; `MenuStyle` at line 187; `MenuChosen` at line 313; `MenuChanged` at line 314; `MenuBack` at line 315 | Title, options and pause menus from one helper function, with a look of its own |
| [`screens`](ui/screens.md#the-screens-example) | `Menu` at `examples/screens/src/lib.rs` line 390; `MenuItem` at line 392; `MenuChosen` at line 611; `MenuChanged` at line 612; `MenuBack` at line 613 | Title, options (a toggle, a slider), a list of eight levels that scrolls, and a pause menu |

### What it costs

- Console status: **built for the console, not run on one yet**.
- One text per item, rewritten only when its words, its value or the focus changes. The
  plugin keeps no list of its own, so sixteen items or sixty make no difference to it;
  a screen has room for about a dozen rows.
- For a d-pad: no pointer, no touch, no scroll bars, no text entry, no tabs and no
  nested layout.
- A list hides rows by emptying their text, so only text items scroll.

## The `menu` example

### What it shows

Which screen the game is on is a Bevy **state**: a title screen, an options screen, a
game and a pause screen, with the menus of `UiPlugin`. It is the smallest whole program
with menus, and the place to learn how screens open and close.

![The game screen of the menu example: a yellow square on dark blue and a line "1 S   START: PAUSE"](images/examples/menu.png)
*`examples/menu` in its game: a square that drifts, and the seconds it has done so.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc menu --run` |
| In a browser | `./x web menu --run` |
| On a console | `./x ps2 menu --release --run` |
| Its checks | `./x pc menu --test`, `./x web menu --test`, `./x ps2 menu --release --test` |

### Controls

| Controller | Keyboard | What it does |
|---|---|---|
| D-pad or left stick | arrow keys, or W A S D | Move the focus; left and right change a value |
| ✕ | Space | Choose |
| △ or ○ | F or V | Back |
| START | Enter | Pause, in the game |

In the PC's window and on the web page the menus are yours from the first frame and the
checks do not run. F1 (or "Play by itself" on the page) starts the program again with
its recording. In a test and on a console a recording presses the buttons for the first
200 frames; after that the controller is yours.

### Its assets

None. There is no `assets/` folder and no script: the text is the built-in font, and
the square and the pause screen's backing are plain rectangles.

### A tour of the source

All of it is `examples/menu/src/lib.rs`.

**The app.** A state is a value of which exactly one is current: here, the screen that
is open. `init_state::<Screen>()` starts on the one marked `#[default]`.

From `examples/menu/src/lib.rs`, lines 60-67:

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    #[default]
    Title,
    Options,
    Game,
    Paused,
}
```

From `examples/menu/src/lib.rs`, lines 111-136:

```rust
    App::new()
        .add_plugins((Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(PAPER))
        // ...
        .init_state::<Screen>()
        .add_systems(Startup, script)
        .add_systems(OnEnter(Screen::Title), open_title)
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Game), open_game)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        // Leaving the game for the title screen (not for the pause screen) ends it.
        .add_systems(OnEnter(Screen::Title), end_game)
        .add_systems(
            Update,
            (
                choose.run_if(not(in_state(Screen::Game))),
                play.run_if(in_state(Screen::Game)),
            ),
        )
        .add_systems(First, checks)
        .run();
```

Three things follow from the state, and they are all a screen needs:

- `OnEnter(Screen::Title)` is a schedule that runs once, when the title screen opens.
  Its system spawns the screen.
- Everything spawned for a screen carries `DespawnOnExit(that screen)`, so it is gone
  when the screen closes. Nothing is cleaned up by hand.
- `.run_if(in_state(Screen::Game))` makes a system run on that screen only. The game
  stands still on the pause screen because `play` simply is not run.

`bevy_state` is not one of the engine's dependencies. The example's `Cargo.toml` adds
it, without `std` and without reflection:

```toml
bevy_state = { version = "0.20", default-features = false, features = ["bevy_app", "critical-section"] }
```

**Opening a screen.** One helper, `open_menu`, spawns a heading and a menu for any
screen; its second half is quoted under [How the items look](#how-the-items-look). Each
screen calls it with its items as pairs of the game's `Item` and a `MenuItem`: the
options screen with a slider for VOLUME, a toggle for TRAIL and a button BACK, both
values taken from the `Settings` resource.

This example places things with plain `Transform`s (the heading at `y = 130`, the menu
at `y = 30`), not with anchors: it is older than they are, and fits both screen heights
only because it keeps to the middle.

**Answering the menus** is `choose`, quoted whole under
[Answering the messages](#answering-the-messages). It runs on every screen but the
game, which has no menu.

**The game and the pause screen.** The game's two entities must outlive the game
screen, because the pause screen shows them behind its menu. So they do not carry
`DespawnOnExit`. Opening the game screen makes them only if they are not there, and
they are removed when the title screen opens:

From `examples/menu/src/lib.rs`, lines 277-280:

```rust
    visited.0.push(Screen::Game);
    if !drifters.is_empty() {
        return; // back from the pause screen
    }
```

From `examples/menu/src/lib.rs`, lines 299-308:

```rust
fn end_game(
    mut commands: Commands,
    mut drift: ResMut<Drift>,
    drifters: Query<Entity, With<Drifter>>,
) {
    for entity in &drifters {
        commands.entity(entity).despawn();
    }
    drift.seconds = 0.0;
}
```

`play` reads START itself and asks for the pause screen. The kit has no pause button of
its own:

From `examples/menu/src/lib.rs`, lines 356-362:

```rust
    if gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::Start))
    {
        next.set(Screen::Paused);
        return;
    }
```

This example does not stop the game's clock, because nothing in it moves by the clock
while `play` does not run. [Pause](ui/screens.md#pause) says when the clock must be stopped too.

**The part that plays by itself.** `script` builds a
[`Recording`](input/more.md#recorded-input-and-games-that-play-by-themselves) from a
table of thirteen presses, each a frame number and a button, and hands it to port 1:
down to OPTIONS, into the options, the volume up twice, TRAIL off, back, PLAY, pause,
RESUME, pause again, QUIT.

**The checks** run once, in the schedule `First` of frame 200, and only when the
program plays by itself.

### What it checks

6 checks (`./x pc menu --test`); the program prints each with `ok` or `FAIL`:

- the script passed through every screen in order
- it ends on the title screen
- left and right changed the options
- a closed screen leaves nothing behind
- the cursor's line is marked
- quitting to the title screen ended the game

What they prove:

- *the script passed through every screen in order*, *it ends on the title screen*:
  every press reached the menu it was meant for and every `next.set` opened its screen:
  Title, Options, Title, Game, Paused, Game, Paused, Title.
- *left and right changed the options*: `MenuChanged` arrived with the new values
  (volume 9, trail off) and the game stored them.
- *a closed screen leaves nothing behind*: `DespawnOnExit` works. At the end there are
  four texts (the heading, two menu lines, the hint), no rectangle and two menu lines.
- *the cursor's line is marked*: exactly one line starts with the mark, and it is
  `* PLAY *` in the focused colour.
- *quitting to the title screen ended the game*: `end_game` ran.

### Ideas to change

In `examples/menu/src/lib.rs`; `./x pc menu --test` after each.

| Change | What happens |
|---|---|
| Remove the line `.add_systems(OnEnter(Screen::Title), end_game)` | After QUIT TO TITLE the square and the seconds stay on the title screen, still, and PLAY carries the old game on. "a closed screen leaves nothing behind" and "quitting to the title screen ended the game" fail |
| In `open_menu`, remove `DespawnOnExit(screen),` from the menu (the line above `Menu::list(40.0).style(look),`) | Every menu ever opened stays on screen and keeps listening, so one press works several menus at once. "the script passed through every screen in order", "a closed screen leaves nothing behind" and "the cursor's line is marked" fail |
| `play.run_if(in_state(Screen::Game)),` → `play,` | The game's seconds count on every screen, and START opens the pause screen from the title screen too. "quitting to the title screen ended the game" fails: the count has gone on since |
| `choose.run_if(not(in_state(Screen::Game))),` → `choose,` | Nothing: the game screen has no menu, so there is no message to answer there. All 6 checks still pass |
| `MenuItem::slider("VOLUME", settings.volume as i32, 0, 10)` → `(.., 0, 8)` | The slider stops at 8, so the recording's second press of right does nothing (`Widget::nudge` in `crates/bevy_ps2/src/ui/menu.rs`). "left and right changed the options" fails: it wants 9 |

The marks and the size of the menu's text are in [Menus: Try changing](#try-changing).

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 263 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 183 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 381 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 349; `GamepadButton` at line 358 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 169 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 163; `self_play` at line 143 |
| [Commands, and when changes apply](lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 305 |
| [States](lifecycle/states.md) | `OnEnter` at `src/lib.rs` line 122; `NextState` at line 318; `DespawnOnExit` at line 182 |
| [Update systems](lifecycle/update.md) | `run_if` at `src/lib.rs` line 131 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 392 |
| [Menus](#menus) | `Menu` at `src/lib.rs` line 196; `MenuItem` at line 178; `MenuStyle` at line 187; `MenuChosen` at line 313; `MenuChanged` at line 314; `MenuBack` at line 315 |
| [Pause](ui/screens.md#pause) | `Paused` at `src/lib.rs` line 66 |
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

### Console status

Built for the console, not run on one since its menus moved to `UiPlugin`. With
`bevy_state` it is larger than a game without: see [Pause](ui/screens.md#pause).

### Files

`examples/menu/src/lib.rs`, `examples/menu/Cargo.toml` (the `bevy_state` line).

### See also

- [The `screens` example](ui/screens.md#the-screens-example): the same four screens with the rest
  of the kit.
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## What is not there

- No pointer and no touch: the kit is for a d-pad. No scroll bars, text entry, tabs or
  nested layout; a screen is a handful of anchored things.
- A list hides rows by emptying their text, so only text items scroll.
- `Bar` is horizontal and has no frame of its own; a `NineSlice` cannot yet be filled
  part of the way.
- An `Anchor` on a child entity is not supported.
- The fade is a plain colour; there are no wipes or cross-fades between two pictures.
- No pause button and no pause state of the engine's own: [Pause](ui/screens.md#pause) is a pattern.
- Not run on a console yet; see the [roadmap](ROADMAP.md).

## Related chapters

- [2D games](2d.md): the rectangles and sprites everything here is made of;
  [Text](2d/text.md): sizes, wrapping, alignment and fonts of your own.
- [Input](input.md): the controller and the keys that stand in for it;
  [an action map](input/more.md#an-action-map) for buttons the player can change.
- [Levels and loading](levels.md): a level change behind a fade, with a
  [loading screen](levels.md#a-loading-screen) in front of it.
- [Time, tweens and random numbers](time.md): what the game's clock drives, and so what
  a pause stops.
- [Display options](display.md): PAL, NTSC and the wide screen that anchors adapt to.
- [`gleamway`](examples/gleamway.md): a whole small game that uses every part of this
  chapter.
