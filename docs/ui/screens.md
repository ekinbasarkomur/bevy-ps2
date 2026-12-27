# Fades, pause and a text box

Moving between screens and stopping the game: a fade to black and back, a pause that
freezes play but not the menu, and a box whose text types itself. The `screens` example
shows them together with the rest of the kit.

## Fades between screens

The whole screen fades to a colour and back. At the moment it is covered the engine
sends a message, and the game swaps what is behind: a state, a level. Nobody sees the
change. The fade is the resource [`Fade`](../reference.md#fade), which
[`UiPlugin`](../ui.md#adding-the-plugin) adds.

![The title screen of the screens example half way into a fade to black: everything is dimmed](../images/ui/fade-half.png)
*`screens` eight frames after PLAY was chosen: half way to black.*

### Start it, and swap when the screen is covered

Two steps. First, when PLAY (or QUIT) is chosen, `screens` notes where it is going and
starts the fade:

From `examples/screens/src/lib.rs`, lines 663-673:

```rust
            Item::Play | Item::Quit => {
                leaving.0 = Some(if *item == Item::Play {
                    Screen::Game
                } else {
                    Screen::Title
                });
                fade.start(CURTAIN, FADE);
                if let Ok((mut menu, ..)) = all_menus.get_mut(message.menu) {
                    menu.active = false;
                }
            }
```

`fade.start(color, seconds)` fades to the colour in that many seconds and back in as
many: here to black in 0.3 s. `leaving` is a resource of the example's own. The menu is
made deaf, so that a second press during the fade does nothing.

Second, a system waits for [`FadeCovered`](../reference.md#fadecovered) and changes the
state then:

From `examples/screens/src/lib.rs`, lines 708-729:

```rust
    for _ in covered.read() {
        seen.messages.push("covered".into());
        // ...
        if let Some(screen) = leaving.0.take() {
            next.set(screen);
        }
    }
    for _ in finished.read() {
        seen.messages.push("fade over".into());
    }
```

(The lines left out read pixels back for the checks.) What happens, frame by frame
(`Fade::step` in `crates/bevy_ps2/src/ui/fade.rs`):

```text
 fade.start      out: darker every frame      covered        back: lighter        clear
     |--------------- 0.3 s ---------------|  covered   |-------- 0.3 s --------|
                                              ^                                  ^
                                         FadeCovered                        FadeFinished
```

- `FadeCovered` is sent in the frame after the first one that was drawn fully covered:
  the frame on the television shows nothing but the colour. Change the state, despawn
  the old level, load the new one.
- The screen stays covered for that frame and the next, and time is not counted in
  them, so work done in the system that reads `FadeCovered` does not shorten the way
  back.
- [`FadeFinished`](../reference.md#fadefinished) is sent when the screen is clear again.

The engine does not stop the controller during a fade. `fade.active()` is true from the
start of a fade to its end, and a game usually ignores the buttons meanwhile:

From `examples/screens/src/lib.rs`, lines 799-802:

```rust
    // Not while the fade into the game is still clearing.
    if fade.active() {
        return;
    }
```

### A change that takes longer: cover, then uncover

For a change spread over several frames (a level that loads a part each frame),
`fade.cover(color, seconds)` fades out and stays covered, and `fade.uncover(seconds)`
clears the screen when the game is ready. `examples/gleamway` leaves every screen this
way:

From `examples/gleamway/src/lib.rs`, lines 454-457:

```rust
fn leave(go: Go, fade: &mut Fade, pending: &mut Pending) {
    fade.cover(CURTAIN, FADE);
    pending.0 = Some(go);
}
```

When `FadeCovered` arrives it switches the level and opens its loading screen, and the
loading screen's system calls `fade.uncover(FADE)` once the level is in. The whole of
it, with the loading bar drawn in front of the fade, is in
[A loading screen: Behind a fade](../levels.md#behind-a-fade).

Use this pair, not `start`, whenever the work happens in an `OnEnter` system: the state
changes one frame after `next.set`, in the second of the two covered frames, and the
time that frame takes is counted by the first frame of the way back. After a long load
the screen would clear in one jump.

### How it is drawn

The graphics chip's plain rectangles cannot be see-through, but its textured ones can.
So the fade is a sprite the size of the screen showing an 8 by 8 white texture (taken
from [video memory](../glossary.md) the first time a fade starts) in the fade's colour,
and what changes is its opacity. It is drawn at `translation.z = Fade::Z`, which is
1000, in front of everything below that, and it exists only while a fade runs. What
must show while the screen is covered (a loading screen, a notice that the game is
being saved) is given a `z` above `Fade::Z`.

The fade runs on real time, so it works while the game's clock is [paused](#pause).

### Settings and defaults

There are no defaults: every call takes its colour and its time.

| Call | What it is |
|---|---|
| `start(color, seconds)` | Out in `seconds`, `FadeCovered`, back in `seconds`, `FadeFinished`. 0 seconds: covered in one frame |
| `cover(color, seconds)` | Fades out and stays covered |
| `uncover(seconds)` | Clears the screen after `cover`; does nothing when no fade is on |
| `active()` | True from the start of a fade to its end |
| `covered()` | True while nothing of the game can be seen |
| `opacity()` | 0 (not at all) to 255 |
| `Fade::Z` | 1000: the fade's `translation.z` |

Called while a fade runs, `start` goes on from as dark as the screen is now.

### Try changing

In `examples/screens/src/lib.rs`; `./x pc screens --test` after each.

| Change | What you see | What the checks report |
|---|---|---|
| `const FADE: f32 = 0.3;` → `1.0` | Each fade takes a second each way. The recording presses START while the fade into the game is still clearing, and `play` ignores it | 4 fail: "the script passed through every screen in order", "every choice, change and step back was reported, in order", "a closed screen, the game and the fade leave nothing behind", "the game stood still while it was paused, and its clock too" |
| `const FADE: f32 = 0.3;` → `0.0` | No fading: the screen is black at once, for a few frames, and then the new screen is there | All 19 checks still pass |
| `const CURTAIN: Color = Color(0, 0, 0);` → `Color(255, 255, 255)` | The screen fades to white and back | All 19 checks still pass: they compare the covered frame with `CURTAIN` |
| `fade.start(CURTAIN, FADE);` → `fade.cover(CURTAIN, FADE);` | After PLAY the screen goes black and stays black: nothing calls `uncover` | 14 of 19 fail, among them "the fade covered the whole screen in its colour, twice" (it covered once) |
| Remove `menu.active = false;` | Nothing in the recording. By hand, ✕ again during the fade chooses PLAY again; `start` then goes on from as dark as the screen is (`Fade::start`) | All 19 checks still pass |
| In `play`, remove the three lines of `if fade.active() { return; }` | Nothing in the recording. By hand, START and ✕ work while the fade into the game is still clearing | All 19 checks still pass |

### Common mistakes

- **The new screen flashes before the fade**: the state was changed when the fade was
  started. Change it when `FadeCovered` arrives.
- **The screen stays black**: `cover` was called and `uncover` never was.
- **The loading screen is black too**: its text and bar are behind the fade. Give them
  a `z` above `Fade::Z`.
- **A second press during the fade starts something else**: the menu was still
  listening. Set its `active` to false, and look at `fade.active()` before reading
  buttons in the game.
- **`FadeCovered` is read but nothing happens**: the system that reads it runs only in
  one state (`run_if`), and the message came in another. Let it run on every screen, as
  `fades` does in `screens`.

### Used in

Every example in which `Fade`, `FadeCovered` or `FadeFinished` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`doors`](../levels/flow.md#the-doors-example) | `Fade` at `examples/doors/src/lib.rs` line 262 | The word of the loading screen stands over the fade |
| [`gleamway`](../examples/gleamway.md) | `Fade` at `examples/gleamway/src/demo.rs` line 533; `FadeCovered` at `examples/gleamway/src/lib.rs` line 672 | `cover` before every change of screen or level, a loading screen above `Fade::Z`, `uncover` when the level is in |
| [`screens`](#the-screens-example) | `Fade` at `examples/screens/src/lib.rs` line 620; `FadeCovered` at line 700; `FadeFinished` at line 701 | `start` on PLAY and on QUIT TO TITLE; the state is swapped on `FadeCovered`; the checks read the covered frame's pixels |

### What it costs

- Console status: **built for the console, not run on one yet**. What a blended sprite
  the size of the screen costs there is still to be measured (`console-todo/ui.md`).
- While it runs: one blended sprite the size of the screen, and 8 by 8 texels of video
  memory that are kept from the first fade on. On a PC and in a browser that is free.
- A plain colour only: no wipes, no cross-fade between two pictures.

## Pause

Pausing is Bevy's own, not the kit's: a state that the game's systems are tied to, and
the game's clock. While both stand still, the menus, the fade and text boxes carry on,
because they run on real time.

![The game of the screens example with a framed panel over it: PAUSED, RESUME with the focus, QUIT TO TITLE](../images/ui/paused.png)
*`screens` paused: the game is still drawn, behind the pause menu's panel.*

### Stop the systems, and stop the clock

There are two things to stop, and they are stopped in different ways.

**The game's own systems** are stopped by a run condition. In `screens` the state
`Screen` has the values `Title`, `Options`, `Game`, `Paused` and `Talk`, and the game's
system runs in one of them:

From `examples/screens/src/lib.rs`, lines 292-304:

```rust
        .add_systems(
            Update,
            (
                // These work on every screen: they only answer the kit's messages.
                menus,
                fades,
                talk.run_if(in_state(Screen::Talk)),
                // The game itself stands still on every other screen.
                play.run_if(in_state(Screen::Game)),
                watch,
            )
                .chain(),
        )
```

The game's entities stay where they are and are still drawn. Which button pauses is the
game's to say; `play` reads START:

From `examples/screens/src/lib.rs`, lines 806-807:

```rust
    if gamepad.just_pressed(GamepadButton::Start) {
        next.set(Screen::Paused);
```

**Everything the engine moves by itself** is stopped by the clock. `Time<Virtual>` is
the game's clock; pausing it stops [tweens, delays and cooldowns](../time.md), sprite
animations, scene animations and `FixedUpdate`, and makes `Time::delta_secs()` 0. The
pause screen stops it on the way in and starts it on the way out:

From `examples/screens/src/lib.rs`, lines 531-541:

```rust
fn open_paused(
    mut commands: Commands,
    mut seen: ResMut<Seen>,
    mut clock: ResMut<Time<Virtual>>,
    round: Res<Round>,
    art: Res<Art>,
) {
    // ...
    clock.pause();
    let here = DespawnOnExit(Screen::Paused);
```

From `examples/screens/src/lib.rs`, lines 567-571:

```rust
fn close_paused(mut clock: ResMut<Time<Virtual>>, mut seen: ResMut<Seen>, round: Res<Round>) {
    seen.clock_stood_still = clock.is_paused();
    seen.resumed_at.push(round.seconds);
    clock.unpause();
}
```

They are registered as `OnEnter(Screen::Paused)` and `OnExit(Screen::Paused)`. The rest
of `open_paused` spawns a panel, the heading and a menu with RESUME and QUIT TO TITLE,
all with `DespawnOnExit(Screen::Paused)`, so the pause screen removes itself.

The game's entities must outlive the game screen, since the pause screen shows them. So
they do not carry `DespawnOnExit(Screen::Game)`; they are removed when the title screen
opens ([the `menu` example](../ui.md#the-menu-example) shows the pattern).

### Without states

`bevy_state` is not part of the engine's dependencies; a game that wants it adds this
line to its own `Cargo.toml`, as both examples do:

```toml
bevy_state = { version = "0.20", default-features = false, features = ["bevy_app", "critical-section"] }
```

A game without it can do the same with a resource of its own: `struct Paused(bool)`,
and `run_if(|paused: Res<Paused>| !paused.0)` on the game's systems. No example does
it that way. The state is worth its size when there are several screens, each with
things to spawn and remove.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Time<Virtual>::pause()`, `unpause()` | running | Stops the game's clock: tweens, delays, cooldowns, sprite and scene animations, `FixedUpdate` |
| `run_if(in_state(Screen::Game))` | | Stops the game's own systems; its entities stay and are still drawn |
| `DespawnOnExit(Screen::Paused)` | | Removes the pause menu when the state is left |

### Try changing

In `examples/screens/src/lib.rs`, unless the row names `examples/menu/src/lib.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| In `open_paused`, remove `clock.pause();` | Nothing here: this game moves only in `play`, which is not run. In a game with tweens or animations they would go on under the pause menu | "the game stood still while it was paused, and its clock too" fails: the clock was running when the pause screen closed |
| `play.run_if(in_state(Screen::Game)),` → `play,` | `play` reads ✕ and START on every screen. The recording's first ✕, meant for the title menu, also asks for the text box, and nothing after that is where it should be | 9 fail and 13 are reported; one of them is "the HUD was read back", which shows only when it was not |
| Both of the above | The same | The same 9 fail |
| In `close_paused`, remove `clock.unpause();` | After the first pause the game never moves again: the square stands, the score and the bar stay, though `play` runs | "the game stood still while it was paused, and its clock too" fails: the game did not move between the two pauses |
| `examples/menu/src/lib.rs`: `play.run_if(in_state(Screen::Game)),` → `play,` | The game's seconds count on every screen, and START pauses from the title screen too | "quitting to the title screen ended the game" fails; the other 5 pass |

### Common mistakes

- **The game stops but an animation or a tween goes on**: only the systems were
  stopped. Pause `Time<Virtual>` too.
- **After the pause the game never moves again**: the clock was paused and never
  unpaused. Unpause it in `OnExit` of the pause state, so every way out does it.
- **The pause menu does not move**: it does on `Time<Real>`. If it stands still, its
  `active` is false, or two menus are listening.
- **Resuming starts a new game**: the system that opens the game screen spawns
  everything again. Let it return early when the game's entities are still there.
- **The button that resumes also acts in the game**: the game's system runs in the
  pause state too and reads the same press. Tie it to the game's state.

### Used in

Every example in which `Paused` or `.pause` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `.pause` at `examples/city/src/tour.rs` line 127 | The tour stops the game's clock while it counts the triangles, so that every count is of the same view |
| [`gleamway`](../examples/gleamway.md) | `Paused` at `examples/gleamway/src/demo.rs` line 322; `.pause` at `examples/gleamway/src/lib.rs` line 828 | START (through an action) opens a pause state with RESUME, OPTIONS and TITLE; the clock is paused so tweens and animations stop |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `Paused` at `examples/lifecycle/src/lib.rs` line 107; `.pause` at line 627 | The clock stops while the pause is on |
| [`menu`](../ui.md#the-menu-example) | `Paused` at `examples/menu/src/lib.rs` line 66 | A pause screen as a state only: the game's system is not run, the clock is left alone |
| [`screens`](#the-screens-example) | `Paused` at `examples/screens/src/lib.rs` line 142; `.pause` at line 540 | A pause state and a paused clock; the checks prove both stood still |

### What it costs

- Console status: **built for the console, not run on one yet**. `bevy_state` has been
  linked into console programs but has not run on a console (`docs/ROADMAP.md`).
- `bevy_state` has a size. Built for the console, `examples/menu` with it took 2490 KiB
  of the 4096 KiB a console program may have, where `examples/bricks`, a 2D game of
  similar size without it, took 2228 KiB. (Both numbers are from the time when `menu`
  still drew its menus by hand; they are sizes of the built program, not of a run.)
  This is why it stays a dependency of the games that want it and is not part of
  `Ps2Plugin`.
- The engine has no pause button of its own.

## A text box that types

Text that is typed out letter by letter, a page at a time, as in a conversation. The
confirm button shows the rest of a page, turns to the next, and after the last page the
engine sends a message.

![The game of the screens example with a framed panel along the bottom holding three lines of text and PRESS X under its right end](../images/ui/text-box.png)
*The text box of `screens`: the first page is complete, and the prompt blinks.*

### A box on a panel

A [`TextBox`](../reference.md#textbox) sits on an entity beside a `Text` and a
[`TextStyle`](../2d/text.md#layout-with-textstyle). The box holds everything there is to
say; the plugin writes into the `Text` as much as has been typed so far.

From `examples/screens/src/lib.rs`, lines 577-598:

```rust
    let panel = commands
        .spawn((
            here,
            art.panel(560.0, 108.0),
            Anchor::BOTTOM,
            Transform::from_xyz(0.0, 0.0, 5.0),
        ))
        .id();
    // The box's top left corner, from the panel's middle. 50 letters a second.
    commands.spawn((
        TextBox::new(STORY, 50.0, TALK_LINES).prompt(PROMPT),
        Text::new("", 2, INK),
        TextStyle {
            align: Align::Left,
            valign: VAlign::Top,
            wrap: TALK_WIDTH,
            ..TextStyle::default()
        },
        Parallax::FIXED,
        Transform::from_xyz(-(TALK_WIDTH as f32) / 2.0, 42.0, 0.1),
        ChildOf(panel),
    ));
```

- `TextBox::new(text, 50.0, 3)`: the text, letters a second, and lines to a page.
- `Text::new("", 2, INK)` is left empty: its size and colour are what count.
- The `TextStyle`'s `wrap` (528 pixels here) is the box's width. The text is broken
  into lines there, between words, and into pages of three lines. `Align::Left` and
  `VAlign::Top` make the entity the box's top left corner.
- The box is a child of a panel that is anchored to the bottom of the safe area, so its
  `Transform` is measured from the panel's middle.
- `.prompt("PRESS X")` is shown under the box's bottom right corner while a page waits,
  in the text's size, colour and font, blinking: 0.4 s shown, 0.4 s hidden. Without it
  there is none; `waiting()` says when to show a sign of your own. With a
  [font of your own](../2d/text.md#fonts-from-a-picture) the prompt can be a picture of
  the button.

A word is typed on the line it will end on from its first letter, so nothing jumps to
the next line while it is typed.

### What ✕ does, and when it is over

The confirm button of [`UiInput`](../ui.md#other-buttons) (✕, Space on the keyboard):

- while a page is being typed, shows the rest of that page at once;
- on a complete page, turns to the next;
- on the last page, sends [`TextBoxFinished`](../reference.md#textboxfinished).

The box keeps showing its last page until the game removes it or gives it more to say
with `text_box.say("…")`, which starts again from the first letter. `screens` goes back
to the game, and `DespawnOnExit(Screen::Talk)` on the panel removes panel and box:

From `examples/screens/src/lib.rs`, lines 740-743:

```rust
    for _ in finished.read() {
        seen.messages.push("text box finished".into());
        next.set(Screen::Game);
    }
```

The message carries `entity`, the box's entity, for a game with more than one. A box
types on real time, like the menus, so it works while the game's clock is paused.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `TextBox::new(text, letters_per_second, lines_per_page)` | | All three are given |
| `speed` | | Letters a second; 0 (or less) shows each page at once |
| `lines` | | Lines to a page; 0 counts as 1 |
| `.prompt("PRESS X")` | none | Blinks under the bottom right corner while a page waits |
| `active` | `true` | Whether confirm is listened to |
| `say(text)` | | Gives it more to say, and starts again |
| `page()`, `pages()` | | The page shown, from 0; how many there are (0 until the box has first been shown) |
| `waiting()`, `finished()` | | The page is complete and waits; the last page has been dismissed |
| `TextStyle::wrap` | 0 | The box's width in pixels. With 0 only a new line in the text itself starts a new line |
| `UiInput::confirm` | `South` (✕) | The button that turns the page |

### Try changing

In `examples/screens/src/lib.rs`; `./x pc screens --test` after each.

| Change | What you see | What the checks report |
|---|---|---|
| `TextBox::new(STORY, 50.0, TALK_LINES)` → `TextBox::new(STORY, 0.0, TALK_LINES)` | Each page is there at once. The recording's first ✕, meant to complete the page, now turns it, so the box closes one press early and the last ✕ opens it again | 8 of 19 fail, among them "it typed letter by letter, and the prompt blinked while the page waited" |
| `TextBox::new(STORY, 50.0, TALK_LINES)` → `TextBox::new(STORY, 200.0, TALK_LINES)` | The letters come four times as fast: a page is typed in about half a second | All 19 checks still pass: the box was still seen half typed |
| Remove `.prompt(PROMPT)` | No `PRESS X` under the box | "the text box broke the text into two pages of three lines" and "it typed letter by letter, and the prompt blinked while the page waited" fail. The first fails only because the example's `talk` system finds the box through its child, and the prompt was the only one |
| `const TALK_LINES: usize = 3;` → `2` | Two lines to a page, so three pages. The prompt moves up under the second line. The recording's presses no longer fit the pages and the box is still open when it ends | 8 of 19 fail, the text box's own among them: "the text box broke the text into two pages of three lines" |
| `const TALK_WIDTH: u32 = 528;` → `400` | The lines are shorter and there are more of them, so the text needs a third page; the panel stays as wide as it was. As with two lines, the recording's presses no longer fit | The same 8 fail |

### Common mistakes

- **All the text is on one line that runs off the screen**: there is no `TextStyle`
  with a `wrap`. The wrap is the box's width.
- **The text overflows its panel**: the panel is as high as you made it; the box does
  not size it. Make it high enough for the lines of a page, and for the prompt under
  them.
- **One press closes the box and chooses in the menu behind**: a text box and a menu
  both listen to confirm. Set the menu's `active` to false while a box is open over it.
- **The box is finished but still there**: it stays until the game despawns it. Read
  `TextBoxFinished`.
- **The prompt is at the wrong place**: it hangs under the box at `wrap` pixels from
  its left edge, so it needs `Align::Left` and `VAlign::Top` on the box.

### Used in

Every example in which `TextBox`, `TextBoxFinished` or `UiInput` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `TextBox` at `examples/gleamway/src/demo.rs` line 345; `TextBoxFinished` at `examples/gleamway/src/lib.rs` line 798 | The story at the start of a new game and a line at its end, 30 letters a second on a panel along the bottom |
| [`screens`](#the-screens-example) | `TextBox` at `examples/screens/src/lib.rs` line 587; `TextBoxFinished` at line 734 | ✕ in the game opens a box that types two pages; the checks watch it half typed and the prompt blinking |

### What it costs

- Console status: **built for the console, not run on one yet**.
- One text, rewritten once per new letter, and one more for the prompt.
- No text entry, and no picture of who is speaking: that is the game's to draw.

## The `screens` example

### What it shows

The whole kit in one small program: a title menu, options with a toggle, a slider and a
list that scrolls, a "game" (a square that drifts) with a HUD anchored inside the safe
area, a pause screen, a text box that types two pages, and fades into the game and back
to the title screen.

![The options screen of the screens example, with its list of levels in a panel](../images/examples/screens.png)
*The options screen while the list of levels has the controller. The options menu is
not active, and still shows where its focus is.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc screens --run` |
| In a browser | `./x web screens --run` |
| On a console | `./x ps2 screens --release --run` |
| Its checks | `./x pc screens --test`, `./x web screens --test`, `./x ps2 screens --release --test` |

`PS2_REGION=ntsc ./x pc screens --test` runs the same checks on a picture 448 pixels
high.

### Controls

| Controller | Keyboard | What it does |
|---|---|---|
| D-pad or left stick | arrow keys, or W A S D | Move the focus; left and right change a value |
| ✕ | Space | Confirm; in the game, open the text box; in the box, the rest of the page or the next page |
| △ or ○ | F or V | Back |
| START | Enter | Pause, in the game |

In the PC's window and on the web page the controller is yours and the clock runs from
the start; the checks do not run. F1 (or "Play by itself" on the page) starts the
program again, playing by itself. In a test and on a console a recording goes through
everything once, for about 13 seconds; then the controller is yours.

### Its assets

None in files. The one texture, 32 by 16 texels, is made in code by `art()`: two icons
of 8 by 8 texels at the left (a heart and a coin, drawn as rows of letters in `ICONS`)
and at the right a panel picture of 16 by 16 with a dark rim, a bright line inside it
and empty corner texels. To change the panel's look, change the three colours `RIM`,
`LINE` and `FILL`, or the rule in `art()` that picks one by the distance from the side.

### A tour of the source

All of it is `examples/screens/src/lib.rs`. Most of its parts are quoted in the
chapter's parts above; the tour says where each is and quotes what is left.

**The app.** The plugins are quoted under [Adding the plugin](../ui.md#adding-the-plugin). Then
come the game's resources, the clock of the part that plays by itself, the state and
one `OnEnter` system per screen:

From `examples/screens/src/lib.rs`, lines 277-291:

```rust
        // The script's clock: one PAL frame a frame. `checks` hands time back. A player
        // gets the real clock from the start.
        .insert_resource(if bevy_ps2::self_play() {
            TimeUpdateStrategy::ManualDuration(Duration::from_millis(20))
        } else {
            TimeUpdateStrategy::Automatic
        })
        .init_state::<Screen>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Screen::Title), (end_game, open_title).chain())
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Game), open_game)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        .add_systems(OnExit(Screen::Paused), close_paused)
        .add_systems(OnEnter(Screen::Talk), open_talk)
```

While the recording plays, every frame counts as a fiftieth of a second whatever the
machine's clock says. The kit runs on real time (key repeat, the fade, the typing), so
this is what makes the checks see the same thing on every machine. The `Update` systems
that follow are quoted under [Pause](#pause): `menus` and `fades` on every screen,
`talk` and `play` each in its state, in that order.

**Setup** loads the texture and describes the panel and the icons
([A panel from a small picture](hud.md#a-panel-from-a-small-picture)), then starts the
recording if the program plays by itself.

**Opening the screens.**

- `open_title`: a heading, a hint and the two-item menu
  ([The smallest menu](../ui.md#the-smallest-menu)).
- `open_options`: the options menu ([Toggles and sliders](../ui.md#toggles-and-sliders)), a
  panel at `z = -1` behind the list, and the list of levels, not active
  ([A list that scrolls](../ui.md#a-list-that-scrolls-and-two-menus-on-one-screen)).
- `open_game`: returns at once when the game is still there (back from the pause screen
  or the text box); otherwise starts a new round and spawns the square and the HUD
  ([Panels, bars and icons](hud.md#panels-bars-and-icons),
  [A score in a corner](hud.md#a-score-in-a-corner)).
- `open_paused`, `close_paused`: [Pause](#pause).
- `open_talk`: [A box on a panel](#a-box-on-a-panel).
- `end_game`: despawns everything marked `InGame` when the title screen opens.

**Answering the kit: `menus`.** One system reads all three menu messages on every
screen. Changes go into `Settings`. A chosen item is looked up by its `Item`; the
levels in the list have none, and that is how they are told apart:

From `examples/screens/src/lib.rs`, lines 636-640:

```rust
    for message in chosen.read() {
        let Ok(item) = items.get(message.item) else {
            // An item without a purpose of its own: one of the levels.
            seen.messages.push(format!("chose level {}", message.index));
            settings.level = message.index;
```

`message.index` is the level's number: no component per level is needed. LEVEL hands
the controller to the list, a chosen level or △ hands it back, and PLAY and QUIT start
the fade ([Fades between screens](#fades-between-screens)). `MenuBack` is answered by
the screen that is open:

From `examples/screens/src/lib.rs`, lines 677-686:

```rust
    for message in back.read() {
        let in_list = all_menus.get(message.menu).is_ok_and(|(.., list)| list);
        seen.messages.push(format!("back {:?}", screen.get()));
        match screen.get() {
            Screen::Options if in_list => to_list = Some(false),
            Screen::Options => next.set(Screen::Title),
            Screen::Paused => next.set(Screen::Game),
            _ => {}
        }
    }
```

**`fades`** swaps the screen when the fade has covered it, and **`talk`** goes back to
the game when the text box is finished; both are quoted in their parts.

**The game: `play`.** The square drifts, the score counts up, and a tenth of the health
goes every half second down to a tenth. The bar and the score are written only when
they differ:

From `examples/screens/src/lib.rs`, lines 778-798:

```rust
    round.seconds += time.delta_secs();
    for mut at in &mut squares {
        at.translation.x = 200.0 * ps2_rt::float::sin(round.seconds * 0.9);
        at.translation.y = 70.0 * ps2_rt::float::sin(round.seconds * 1.8);
    }
    // A tenth of the health goes every half second, down to a tenth.
    let lost = (round.seconds * 2.0) as u32;
    round.health = (10 - lost.min(9)) as f32 / 10.0;
    round.score = (round.seconds * 10.0) as u32;
    // ...
    if let Ok(mut text) = scores.single_mut() {
        let shown = format!("{}", round.score);
        if text.text != shown {
            text.text = shown;
        }
    }
```

Then, unless a fade is still running, START asks for the pause screen and ✕ for the
text box.

**The part that plays by itself.** `script` builds a
[`Recording`](../input/more.md#recorded-input-and-games-that-play-by-themselves) with a
helper that presses a button for two frames and lets go for eight:

From `examples/screens/src/lib.rs`, lines 310-324:

```rust
fn tap(script: Recording, button: GamepadButton) -> Recording {
    script.hold(button, 2).wait(8)
}

/// What the script does, from the title screen through everything and back.
fn script() -> Recording {
    use GamepadButton::*;
    let mut script = Recording::new().wait(10);
    // Title: up from PLAY goes round to OPTIONS; confirm.
    script = tap(tap(script, DPadUp), South);
    // Options: MUSIC off; VOLUME up for as long as right is held (0.6 s: at once,
    // after 0.4 s and 0.12 s later: three steps); LEVEL opens the list.
    script = tap(tap(script, DPadRight), DPadDown);
    script = script.hold(DPadRight, 30).wait(8);
    script = tap(tap(script, DPadDown), South);
```

It goes on: four pushes of the stick down the list, ✕ on FOUNDRY, ○ out of the options,
PLAY and a second of the game, START and △, ✕ four times for the text box, then START,
down and ✕ on QUIT TO TITLE. The whole recording is 633 frames.

**The checks** need to know what happened on the way, so the resource `Seen` collects
it: every screen opened, every message of the kit as a line of text, the game's clock
at each pause and resume, and pixels. `watch` reads the HUD back from the picture once,
a second into the game, with `Snapshot::take`; `fades` reads five pixels of each
covered frame. `checks` runs once, in `First`, five frames after the recording ends
(frame 638), hands the clock back and compares.

### What it checks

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
(The twentieth, "the HUD was read back", is reported only if the HUD never was.)

What they prove, by group:

- **Menus** (the first seven). The sixteen messages arrived in the one right order:
  the focus wrapped from PLAY up to OPTIONS, the toggle sent 0, the held direction sent
  6, 7 and 8, the list reported index 4, back was reported once per press, and each
  fade sent `FadeCovered` and `FadeFinished`. The list showed HARBOUR, ROOFTOPS and
  `* FOUNDRY *` with its scroll at 2. At the end one active menu, four texts, no
  sprite, no rectangle and no fade are left.
- **Pause.** The game's own seconds were the same at each pause and resume, the clock
  was paused when the pause screen closed, and the game did move between the two
  pauses.
- **Anchors.** The panel's and the score's `Transform`s are exactly where the screen's
  size and `SafeArea` say, on PAL and NTSC.
- **Panels, bar, icon.** Pixels read back from the picture: the corner texel of each
  corner is empty, the rim and the line are where a corner drawn at twice its size
  puts them, the top edge is rim then line, the middle is the fill colour; the bar is
  filled for exactly 112 of 140 pixels at a health of 0.8; a pixel of the heart is red.
- **Fade.** The centre and the four corners of both covered frames were exactly the
  fade's colour, and the state at those moments was still the old one (Title, then
  Paused).
- **Text box.** Two pages; the first has three lines, none wider than the box, none
  ending in a space, together the start of the story; it was seen half typed, and the
  prompt was seen both shown and hidden while the page waited.

### Ideas to change

Each part of the chapter has a "Try changing" table of changes to this example:
[Menus](../ui.md#menus), [Panels, bars and icons](hud.md#panels-bars-and-icons),
[Anchors and the TV's safe area](hud.md#anchors-and-the-tvs-safe-area),
[Fades between screens](#fades-between-screens), [Pause](#pause) and
[A text box that types](#a-text-box-that-types). A few more that touch the example as
a whole:

| Change | What happens |
|---|---|
| `const HUD: Vec2 = Vec2::new(200.0, 40.0);` → `Vec2::new(260.0, 40.0)` | The HUD's panel is wider and still in its corner, because its edge is what the anchor lines up. The heart and the bar move with its middle. All 19 checks still pass |
| `const RIM: u32 = pixel(20, 22, 40);` → `pixel(200, 40, 40)` | Every panel has a red rim: the HUD, the list, the pause screen, the text box. All 19 checks still pass (they compare with `RIM`) |
| In `main`, `volume: 5` → `volume: 2` | The options open at `VOLUME < 2 >` and the recording takes it to 5. "every choice, change and step back was reported, in order" and "the toggle, the slider and the list set the options" fail: they want 6, 7, 8 (the lists in `checks`) |
| In `main`, `level: 0` → `level: 6` | The list opens on ORCHARD, already scrolled. The recording's four pushes down stop at SUMMIT, the last item, because the list does not wrap (`move_focus` in `crates/bevy_ps2/src/ui/menu.rs`). The checks on the messages, the options and the list fail: they want level 4 (`checks`) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 465 |
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 178 |
| [A scrolling 2D camera and parallax](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) | `Parallax` at `src/lib.rs` line 485 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 372; `TextStyle` at line 501; `Align` at line 502; `VAlign` at line 503 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 267 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 816 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 770; `GamepadButton` at line 310 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 365 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 310; `self_play` at line 279 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 604 |
| [Sub-states and pausing](../lifecycle/pause.md) | `Virtual` at `src/lib.rs` line 534 |
| [States](../lifecycle/states.md) | `OnEnter` at `src/lib.rs` line 286; `OnExit` at line 290; `NextState` at line 618; `DespawnOnExit` at line 385 |
| [Update systems](../lifecycle/update.md) | `run_if` at `src/lib.rs` line 298 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 907 |
| [Menus](../ui.md#menus) | `Menu` at `src/lib.rs` line 390; `MenuItem` at line 392; `MenuChosen` at line 611; `MenuChanged` at line 612; `MenuBack` at line 613 |
| [Panels, bars and icons](hud.md#panels-bars-and-icons) | `NineSlice` at `src/lib.rs` line 177; `Bar::new` at line 491 |
| [Anchors and the TV's safe area](hud.md#anchors-and-the-tvs-safe-area) | `Anchor` at `src/lib.rs` line 373; `SafeArea` at line 895 |
| [Fades between screens](#fades-between-screens) | `Fade` at `src/lib.rs` line 620; `FadeCovered` at line 700; `FadeFinished` at line 701 |
| [Pause](#pause) | `Paused` at `src/lib.rs` line 142; `.pause` at line 540 |
| [A text box that types](#a-text-box-that-types) | `TextBox` at `src/lib.rs` line 587; `TextBoxFinished` at line 734 |
- **Engine types:** [`Align`](../reference.md#align), [`Anchor`](../reference.md#anchor),
  [`Bar`](../reference.md#bar), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`Fade`](../reference.md#fade),
  [`FadeCovered`](../reference.md#fadecovered),
  [`FadeFinished`](../reference.md#fadefinished),
  [`FrameStats`](../reference.md#framestats), [`Menu`](../reference.md#menu),
  [`MenuBack`](../reference.md#menuback), [`MenuChanged`](../reference.md#menuchanged),
  [`MenuChosen`](../reference.md#menuchosen), [`MenuItem`](../reference.md#menuitem),
  [`NineSlice`](../reference.md#nineslice), [`Parallax`](../reference.md#parallax),
  [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Recording`](../reference.md#recording),
  [`SafeArea`](../reference.md#safearea), [`SpriteSheet`](../reference.md#spritesheet),
  [`Text`](../reference.md#text), [`TextBox`](../reference.md#textbox),
  [`TextBoxFinished`](../reference.md#textboxfinished),
  [`TextStyle`](../reference.md#textstyle), [`UiPlugin`](../reference.md#uiplugin),
  [`VAlign`](../reference.md#valign). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Built for the console, not run on one yet. What to run, what to look at on a television
and what to measure there is written down in `console-todo/ui.md`.

### Files

`examples/screens/src/lib.rs`, `examples/screens/Cargo.toml`.

### See also

- [The `menu` example](../ui.md#the-menu-example): the four screens alone, without the rest of
  the kit.
- [`gleamway`](../examples/gleamway.md): the same kit in a whole small game, with a
  loading screen in front of the fade.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
