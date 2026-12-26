# Input

The controller in port 1 is a Bevy `Gamepad`: `Ps2Plugin` reads it at the start of every
frame and feeds Bevy's own input systems, so game code is ordinary Bevy. The one in
port 2 is a second `Gamepad`.

On this page: [buttons](#buttons) · [keyboard and mouse](#keyboard-and-mouse) ·
[the three platforms](#the-three-platforms) ·
[games that play by themselves](#games-that-play-by-themselves) ·
[a second controller](#a-second-controller) · [an action map](#an-action-map) ·
[rumble](#rumble) · [a dead zone for the sticks](#a-dead-zone-for-the-sticks) ·
[pressure-sensitive buttons](#pressure-sensitive-buttons) ·
[recorded input for tests](#recorded-input-for-tests) · [without Bevy](#without-bevy).

**Not run on a console yet:** the second controller, rumble, pressure and the dead zone
were written and tested on PC and web. Reading one controller's buttons and sticks is
as it was, and that has run on a console.

```rust
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};

fn steer(gamepads: Query<&Gamepad>, mut players: Query<&mut Transform, With<Player>>) {
    // No controller plugged in: no Gamepad entity, and nothing to do.
    let Some(gamepad) = gamepads.iter().next() else { return };
    let mut walk = gamepad.left_stick();              // Vec2, each axis −1..1, up is +y
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad();                        // a worn stick never rests at exactly 0
    }
    if gamepad.just_pressed(GamepadButton::South) { /* ✕ went down this frame: jump */ }
    if gamepad.pressed(GamepadButton::RightTrigger) { /* R1 is held */ }
}
```

- `pressed(button)` is true while a button is held, `just_pressed` only in the frame it
  goes down, `just_released` in the frame it comes up.
- `left_stick()`, `right_stick()` and `dpad()` give a `Vec2`; `get(GamepadAxis::LeftStickX)`
  gives one axis as `Option<f32>`.
- The `Gamepad` appears when a controller is plugged in and goes when it is pulled out,
  so always go through the query.
- On a console the controller is switched to analog mode and locked there when it is
  plugged in, so the sticks work without the player pressing ANALOG.

## Buttons

| PS2 controller | Bevy `GamepadButton` | Keyboard and mouse, in a browser and in the PC's window | Standard gamepad in a browser |
|---|---|---|---|
| ✕ | `South` | Space | button 0 (A / ✕) |
| ○ | `East` | V | button 1 (B / ○) |
| □ | `West` | C | button 2 (X / □) |
| △ | `North` | F | button 3 (Y / △) |
| L1 | `LeftTrigger` | Q | button 4 |
| R1 | `RightTrigger` | E | button 5 |
| L2 | `LeftTrigger2` | right mouse button | button 6 |
| R2 | `RightTrigger2` | left mouse button | button 7 |
| SELECT | `Select` | Tab | button 8 |
| START | `Start` | Enter | button 9 |
| L3 (left stick pressed) | `LeftThumb` | left Shift | button 10 |
| R3 (right stick pressed) | `RightThumb` | middle mouse button | button 11 |
| D-pad up, down, left, right | `DPadUp`, `DPadDown`, `DPadLeft`, `DPadRight` | arrow keys | buttons 12 to 15 |
| Left stick | `GamepadAxis::LeftStickX`, `LeftStickY` | W A S D | axes 0 and 1 |
| Right stick | `GamepadAxis::RightStickX`, `RightStickY` | mouse movement | axes 2 and 3 |

Stick axes run from −1 to 1 with up and right positive (the console reports down as
positive; the plugin turns it over).

## Keyboard and mouse

Games read only the controller. In a browser (the page of `./x web <game> --run`, and
the gallery) and in the window of the PC build (`./x pc <game> --run`), the keyboard
and the mouse imitate the controller in port 1: pressing Space is exactly pressing ✕.
The layout is fixed and the same for every game, as in the table above. Keys are named
by where they are on the keyboard, not by what is printed on them, so W A S D is that
block of keys on any layout. F, C, V and Space sit like the controller's diamond: △ on
top, □ on the left, ○ on the right, ✕ below.

- **W A S D are the left stick**, at full tilt: one key pushes that axis all the way,
  two together are the stick's corner, with both axes all the way.
- **The mouse is the right stick.** Every frame, for each axis, the stick becomes its
  last value times 0.5 plus the pixels the mouse moved this frame divided by 32, kept
  between −1 and 1. So the stick springs back to the centre when the mouse stops (half
  of it is left each frame: from full tilt to the centre in about 7 frames), and a
  steady 16 pixels a frame (800 pixels a second at 50 frames a second) is full tilt.
  Moving the mouse up is the stick up (positive y in `right_stick()`), as on a pad. No
  dead zone is added; the game's [dead zone](#a-dead-zone-for-the-sticks) applies as for
  a pad.
- The table and these numbers live in `crates/bevy_ps2/src/desktop/keys.rs` and
  `web/player.js`; a test keeps the two equal, so the window and the page behave alike.
  `node tools/page-keys.mjs <game>` (after `./x web <game>`) runs the page's part under
  Node with a stand-in for the browser: it presses keys and mouse buttons, moves the
  mouse, and checks what the game is sent and what the page keeps from the browser.

**On the web page**, clicking the game's picture takes the mouse (the browser's
pointer lock): the cursor hides and the mouse moves without limit. Escape gives it
back. Mouse buttons count only while the page has the mouse, so the click that takes it
presses nothing. While the game has the keyboard, the page stops the browser's own use
of the game's keys: Space and the arrows scroll nothing, Tab does not move to the next
field, F does not start a search as you type, and a right click opens no menu over the
picture. Keys held with Ctrl, Cmd or Alt are left to the browser. In the gallery the game
has the keyboard while its picture has the orange frame.

A real gamepad in the browser is port 1 too, together with the keyboard and mouse: the
buttons of both count, and for each stick axis the one pushed further counts. A second
gamepad is port 2.

**In the PC's window**, a click in the window takes the mouse: the cursor is hidden
while it is over the window. Escape gives the mouse back; Escape while the mouse is free
closes the window. The window cannot hold the pointer inside it, so at the edge of the
screen the mouse stops turning the stick; move it back. A gamepad is not read in the
window yet.

F1, in both, starts the game again playing by itself (see
[Games that play by themselves](#games-that-play-by-themselves)).

## The three platforms

| | Where the input comes from |
|---|---|
| PS2 | Controller ports 1 and 2, through the console's own pad drivers |
| Web | The page (`web/player.js`) turns the keyboard and mouse, and a gamepad with the "standard" layout if one is connected, into the same buttons and sticks every frame |
| PC, in a window (`--run`) | The window turns the keyboard and mouse into the same buttons and sticks every frame, by the same path as the web page: the controller is always "plugged in". A gamepad is not read yet |
| PC, in a test or a plain build | Nothing: no controller is ever connected there. That is what the tests rely on |

Because the test runners have no controller, a game's checks must not need one. The
examples deal with that in one of two ways: the checks run before anything depends on
input, or a short script stands in for the player for the first seconds (see
[Testing a game](testing.md#checks-for-games-that-need-a-player)). A script can also
be a [recording](#recorded-input-for-tests) played in place of the controller. Such a
script runs only where nobody plays: see the next section.

## Games that play by themselves

About 25 examples drive themselves at the start, with a `Recording` played in place of
the controller or a script that steers, so that their checks see the same game on every
machine. That is right for a test and wrong for a person who has just opened the game to
play it. One switch, `bevy_ps2::self_play()`, says which it is:

| Where the game runs | `self_play()` | `self_play_asked()` |
|---|---|---|
| The console, every test (`./x pc <game> --test`, `./x web <game> --test`, the console's test runs), the gallery's pictures | true | false |
| The PC's window (`./x pc <game> --run`), the web page, the gallery's player | false | false |
| The same, after F1 or "Play by itself" | true | true |

- Under test and on the console nothing changed: every script runs, and every check and
  checksum is as before.
- In the window and on the page the game waits for the player: the controller is the
  player's from the first frame, and no script and no checks run.
- **F1** (in the window and on the page), or the **Play by itself** button (on the web
  page and in the gallery's player), starts the game again from its beginning, playing by
  itself exactly as its test does. F1 again starts it again for the player. The window
  does this by starting the program again with `PS2_SELF_PLAY=1` in its environment;
  the page calls the program's `ps2_set_self_play` before starting it.
- The switch does not change while a game runs, so a game may read it at start-up or
  every frame.
- `self_play_asked()` is true only after F1 or the button. It is for a game that hands
  the controller to a player it sees plugged in, as `examples/gleamway` does: in the
  window and on the page the keyboard always counts as plugged in, and a player who
  asked to watch should still get the show.

A game of your own that drives itself for its test should ask before starting its
script. It is one line:

```rust
app.add_systems(Startup, start_demo.run_if(bevy_ps2::self_play));
```

or `if bevy_ps2::self_play() { controllers.play(Port::ONE, script); }`.

## A second controller

Each plugged-in controller is an entity with a `Gamepad`. The entity also has a `Port`,
which says which socket it is in: `Port::ONE` or `Port::TWO`.

```rust
use bevy_ps2::Port;

fn steer(gamepads: Query<(&Gamepad, &Port)>, mut players: Query<(&Player, &mut Transform)>) {
    for (gamepad, port) in &gamepads {
        // This game's `Player(0)` is steered from port 1, `Player(1)` from port 2.
        for (player, mut at) in &mut players {
            if Port(player.0) == *port {
                at.translation += (gamepad.left_stick() * 3.0).extend(0.0);
            }
        }
    }
}
```

- A game for one player that reads `gamepads.iter().next()` takes whichever controller
  is plugged in. To insist on port 1, look for `Port::ONE`.
- Plugging in and pulling out arrive as Bevy's `GamepadConnectionEvent`, one for each
  controller. The entity stays (without its `Gamepad`) while the controller is out, so
  `Query<&Port>` still knows whose event it is.
- In a browser the keyboard, the mouse and the first gamepad are port 1, a second
  gamepad is port 2. The multitap is not supported.

With an [action map](#an-action-map) none of this is needed: actions are asked for per
port.

## An action map

A game that asks "is ✕ pressed?" everywhere cannot let the player choose another
button. With the action map the game names what a player can *do*, binds each of those
to buttons, sticks or d-pad directions in one place, and from then on reads actions.

**1. Name the actions.** An action is a number from 0 to 15; give each a constant.

```rust
use bevy_ps2::{Action, Actions, Binding, Port};

const MOVE: Action = Action(0);
const JUMP: Action = Action(1);
const STEER: Action = Action(2);
```

**2. Bind them**, once, in a `Startup` system. `Actions` is a resource the plugin adds.
`bind` adds to what an action has, for both players; up to four bindings each.

```rust
fn setup(mut actions: ResMut<Actions>) {
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);                          // either moves
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(STEER, Binding::Axis(GamepadAxis::LeftStickX));
    actions.bind(STEER, Binding::Pair(GamepadButton::DPadLeft, GamepadButton::DPadRight));
}
```

**3. Read them**, per player, in any system from `Update` on.

```rust
fn play(actions: Res<Actions>) {
    let player = actions.player(Port::ONE);
    let walk = player.axis(MOVE);              // Vec2, length up to 1, up is +y
    if player.just_pressed(JUMP) { /* this frame only */ }
    if player.pressed(JUMP) { /* while held */ }
    let wheel = player.value(STEER);           // −1 to 1
}
```

**4. Change a binding while the game runs**, from an options screen: for one player
with `player_mut`, without touching the other.

```rust
actions.player_mut(Port::TWO).rebind(JUMP, Binding::Button(GamepadButton::North));
```

`rebind` replaces all of an action's bindings by one; `bind`, `unbind` and `clear` do
the smaller steps, and `bindings(action)` lists them for the screen. To let the player
press the button they want, look through the `Gamepad`'s `get_just_pressed()` in the
options screen and bind what turns up.

What each kind of binding gives:

| Binding | `pressed` | `value` | `axis` |
|---|---|---|---|
| `Button(b)` | the button is down | 1 (or the [pressure](#pressure-sensitive-buttons)) | (value, 0) |
| `Pair(negative, positive)` | one of the two is down | −1, 0 or 1 | (value, 0) |
| `Axis(a)` | pushed at least half way, either way | −1 to 1 | (value, 0) |
| `Positive(a)`, `Negative(a)` | pushed at least half way that way | 0 to 1 | (value, 0) |
| `LeftStick`, `RightStick`, `Dpad` | pushed at least half way | how far, 0 to 1 | the direction |

The d-pad's directions are buttons (`Button(GamepadButton::DPadUp)`); a stick's are
`Positive` and `Negative` of an axis, so "menu down" can be
`Negative(GamepadAxis::LeftStickY)` beside `Button(GamepadButton::DPadDown)`. When an
action has several bindings, the one pushed furthest counts. A player without a
controller has every action let go.

The keyboard and mouse of the web and PC builds need no bindings of their own: they
arrive as the controller in port 1 (see [Keyboard and mouse](#keyboard-and-mouse)). The map has a fixed size and allocates
nothing; a game that binds nothing pays nothing for it. `examples/players` uses all of
this.

## Rumble

A controller has two motors. Bevy's own request drives them: send a
`GamepadRumbleRequest` for the controller's entity.

```rust
use bevy_input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use core::time::Duration;

fn bump(mut rumbles: MessageWriter<GamepadRumbleRequest>, gamepads: Query<(Entity, &Port), With<Gamepad>>) {
    for (gamepad, port) in &gamepads {
        if *port == Port::ONE {
            rumbles.write(GamepadRumbleRequest::Add {
                gamepad,
                duration: Duration::from_millis(200),
                intensity: GamepadRumbleIntensity { strong_motor: 0.6, weak_motor: 1.0 },
            });
        }
    }
}
```

- `strong_motor` is the large motor, with a strength from 0 to 1 (the controller takes
  0 to 255). `weak_motor` is the small one, which is only on or off: any value above 0
  switches it on.
- A rumble ends by itself when its time is up. Several at once add up (four per
  controller; a fifth replaces the one that would end first).
  `GamepadRumbleRequest::Stop { gamepad }` ends them all.
- The motors stop when the controller is pulled out and when the game ends, whether by
  `AppExit`, a finished test or a panic.
- The first rumble after a controller is plugged in starts a few frames late: that is
  when the controller is told how its motors are driven.
- In a browser the request goes to the gamepad if it can vibrate; the keyboard, the mouse
  and the PC build ignore it. `Controllers::rumble(port)` says what the motors were last asked
  to do, on every platform, for meters and tests.

## A dead zone for the sticks

A stick that has seen use does not rest at exactly (0, 0), and few reach 1 in every
direction. Set a dead zone per port, once:

```rust
use bevy_ps2::{Controllers, DeadZone, Port};

fn setup(mut controllers: ResMut<Controllers>) {
    controllers.set_dead_zone(Port::ONE, DeadZone::new(0.2, 0.95));
}
```

Up to the first number (the stick's distance from its centre) `left_stick()` and
`right_stick()` read (0, 0); from there the reading grows evenly and has length 1 at
the second. It is measured on the stick as a whole, so directions are not bent towards
the axes. The start is `DeadZone::NONE`: sticks are reported as the controller sends
them, which is what the examples that do their own thresholding expect.

Bevy has a filter of its own, `GamepadSettings`, and the plugin does not use it. The
plugin does not add Bevy's `InputPlugin`: it writes each controller's buttons and sticks
straight into its `Gamepad`, as they come (with the dead zone above taken out), and any
button with a value above 0 counts as pressed. A `GamepadSettings` component on the
entity (Bevy adds a default one with the `Gamepad`) changes nothing, and Bevy's other
gamepad messages (`GamepadEvent`, `GamepadButtonChangedEvent` and the like) are not
sent: `GamepadConnectionEvent` and `GamepadRumbleRequest` are the two there are.

## Pressure-sensitive buttons

A DualShock 2 measures how hard the d-pad, the four face buttons and L1, R1, L2 and R2
are pressed. Ask for it once:

```rust
fn setup(mut controllers: ResMut<Controllers>) {
    controllers.enable_pressure();
}

fn drive(gamepads: Query<&Gamepad>) {
    let Some(gamepad) = gamepads.iter().next() else { return };
    let throttle = gamepad.get(GamepadButton::South).unwrap_or(0.0);   // 0 to 1
}
```

- `Gamepad::get(button)` is 0 for a button that is up and runs from just above 0 to 1
  for one that is down. `pressed`, `just_pressed` and `just_released` do not change:
  they follow the controller's own word on whether the button is down.
- Without `enable_pressure`, for SELECT, START, L3 and R3, for other controllers, on
  the web and on a PC, a button that is down reads 1. Write the game so that 1 is a
  sensible value.
- With pressure on, `Gamepad::dpad()` is no longer made of whole numbers: it is built
  from the four d-pad values. Use `pressed(GamepadButton::DPadUp)` where a yes or no is
  wanted.
- In an [action map](#an-action-map), `value` of a `Button` binding is the pressure.
- Recordings do not hold pressures: a played-back button reads 1.

## Recorded input for tests

The PC build and the test runners have no controller. A `Recording` is what a
controller did, frame by frame; `Controllers::play` feeds one to the game in place of
the controller in a port. The game cannot tell: buttons, sticks, `just_pressed`,
actions, plugging in and pulling out all happen as if somebody played. It is the same
on every run and on all three platforms.

**Written in code**, a script is a chain of steps:

```rust
use bevy_ps2::{Controllers, Port, Recording};

fn setup(mut controllers: ResMut<Controllers>) {
    let script = Recording::new()
        .wait(10)                              // nothing for 10 frames
        .stick(1.0, 0.0, 30)                   // left stick right for 30
        .hold(GamepadButton::South, 1)         // a tap on ✕
        .hold_all(&[GamepadButton::DPadUp, GamepadButton::East], 5)
        .unplugged(3);                         // pulled out for 3
    controllers.play(Port::ONE, script);
}
```

The first step is what the game sees in its first frame. `state(left, right, buttons,
frames)` sets both sticks and buttons at once. When the recording ends, the real
controller is back; `playing(port)` says whether it still runs and `stop_playing(port)`
ends it early.

**Taken from a player**, for a demo that plays itself or a test of a longer run:

```rust
controllers.record(Port::ONE, 3000);                  // room for 3000 frames, taken now
// … some frames later …
if let Some(recording) = controllers.stop_recording(Port::ONE) {
    recording.save("host:demo.pad").ok();             // demo.pad on the development machine
}
```

and on a later run `Recording::load("host:demo.pad")`, or, for a file in the game's
`assets/`, `Recording::from_bytes(&ps2_rt::fs::asset("demo.pad")?)`. Recording takes no
memory while it runs (10 bytes are set aside per frame of room); frames that do not
differ share an entry, so a file is small. A web page cannot write files.

A game that plays a recording (or any script) for its test should start it only when
`bevy_ps2::self_play()` is true, so that a person who opens the game gets the controller
(see [Games that play by themselves](#games-that-play-by-themselves)).

A recording replays the *controller*, not the game: the game does the same only if
everything else it depends on is the same. Move things per frame, or keep the checks
tolerant, where a console's clock could differ from a PC's (see
[Testing a game](testing.md#scripted-and-recorded-input)).

## What it costs

- **Reading the controllers** is done once a frame for the two ports, before the game's
  systems run. Only what changed since the last frame is written to the `Gamepad`
  component, so a controller nobody touches costs a comparison. This is the part that
  has run on a console; its time is inside every frame time this book quotes (for
  example the 2.8 ms of `examples/quads`, see
  [Performance](performance.md#what-things-cost)).
- **The action map** has a fixed size (two players, a fixed number of actions and
  bindings), allocates nothing, and is worked out once a frame only in a game that
  binds something: a game that binds nothing has none of its code. Not measured on
  a console yet.
- **Rumble, pressures, the dead zone and a recording** cost nothing until a game asks
  for them. Not run on a console yet.

## Not there yet

The multitap (more than two controllers), and controllers other than the standard pad
(steering wheels, light guns, a mouse or keyboard read as such: they only imitate the
controller). A gamepad in the PC build's
window is on the [roadmap](ROADMAP.md).

## Without Bevy

`ps2-pad` works on its own, as `examples/gamepad` shows:

```rust
ps2_pad::init().unwrap();
let pad = ps2_pad::Pad::open(0).unwrap();
if let Some(input) = pad.read() {
    if input.buttons.pressed(ps2_pad::Buttons::CROSS) { /* … */ }
    let (x, y) = input.left;      // −128..127, down and right positive
}
```

`Pad::open(1)` is port 2. `pad.set_rumble(small, large)` sets the two motors (on or
off, and 0 to 255) until told otherwise; `ps2_pad::stop_rumble()` stops them all.
`pad.enable_pressure()` and `pad.read_all()` give the pressure on each button, in the
order of `ps2_pad::PRESSURE_ORDER`.

## The features of this chapter, one by one

### The controller

#### What it is

The controller in port 1 is a Bevy `Gamepad`. The plugin reads it at the start of
every frame, so game code is ordinary Bevy: buttons that are held, buttons that went
down this frame, two sticks and a d-pad.

#### Turn it on

Nothing to switch on: `Ps2Plugin` reads the controllers in every game. The `Gamepad`
entity appears when a controller is plugged in and goes when it is pulled out, so
always go through a query.

#### Smallest example

```rust
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};

fn steer(gamepads: Query<&Gamepad>, mut players: Query<&mut Transform, With<Player>>) {
    // No controller plugged in: no Gamepad entity, and nothing to do.
    let Some(gamepad) = gamepads.iter().next() else { return };
    let mut walk = gamepad.left_stick();              // Vec2, each axis −1..1, up is +y
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad();                        // a worn stick never rests at exactly 0
    }
    if gamepad.just_pressed(GamepadButton::South) { /* ✕ went down this frame: jump */ }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `pressed`, `just_pressed`, `just_released` | | Held; went down this frame; came up this frame |
| `left_stick()`, `right_stick()`, `dpad()` | | A `Vec2`, each axis −1 to 1, up and right positive |
| `controllers.set_dead_zone(port, zone)` | `DeadZone::NONE` | How much of a stick's travel reads as (0, 0) and as all the way |
| `DeadZone::new(inner, outer)` | | For example `DeadZone::new(0.2, 0.95)` |
| `controllers.enable_pressure()` | off | `Gamepad::get(button)` then runs from just above 0 to 1 on a DualShock 2; otherwise a button that is down reads 1 |

The names of the buttons (✕ is `South`, R1 is `RightTrigger`) are in the guide's
[table of buttons](#buttons).

#### Blender properties

None: this is set in code.

#### Example program

- [`quads`](getting-started.md#the-quads-example): a player square moved with the left stick or d-pad.
- [`players`](#the-players-example): a dead zone and button pressure, with two
  controllers.
- [`gamepad`](#the-gamepad-example): the controller without Bevy, through `ps2-pad`.

#### Used in

Every example in which `Gamepad`, `GamepadButton` or `DeadZone` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Gamepad` at `examples/aim/src/lib.rs` line 295; `GamepadButton` at line 116 |  |
| [`aim-targets`](aim.md#the-aim-targets-example) | `Gamepad` at `examples/aim-targets/src/lib.rs` line 259 |  |
| [`beep`](audio.md#the-beep-example) | `Gamepad` at `examples/beep/src/lib.rs` line 87; `GamepadButton` at line 101 |  |
| [`bricks`](examples/bricks.md) | `Gamepad` at `examples/bricks/src/lib.rs` line 236; `GamepadButton` at line 261 |  |
| [`bumps`](collision.md#the-bumps-example) | `Gamepad` at `examples/bumps/src/lib.rs` line 370; `GamepadButton` at line 407 |  |
| [`cameras`](camera.md#the-cameras-example) | `Gamepad` at `examples/cameras/src/lib.rs` line 307; `GamepadButton` at line 324 |  |
| [`climb`](climbing.md#the-climb-example) | `Gamepad` at `examples/climb/src/lib.rs` line 278; `GamepadButton` at line 332 |  |
| [`debugs`](debugging.md#the-debugs-example) | `GamepadButton` at `examples/debugs/src/script.rs` line 88 |  |
| [`echoes`](audio.md#the-echoes-example) | `Gamepad` at `examples/echoes/src/lib.rs` line 178; `GamepadButton` at line 220 |  |
| [`embers`](particles.md#the-embers-example) | `Gamepad` at `examples/embers/src/lib.rs` line 377; `GamepadButton` at line 404 |  |
| [`feet`](ik.md#the-feet-example) | `Gamepad` at `examples/feet/src/lib.rs` line 247; `GamepadButton` at line 272 |  |
| [`forage`](examples/forage.md) | `Gamepad` at `examples/forage/src/lib.rs` line 303; `GamepadButton` at line 328 |  |
| [`gallery`](examples/gallery.md) | `Gamepad` at `examples/gallery/src/lib.rs` line 170; `GamepadButton` at line 184 |  |
| [`gleamway`](examples/gleamway.md) | `Gamepad` at `examples/gleamway/src/demo.rs` line 197; `GamepadButton` at line 76 |  |
| `grabs` | `Gamepad` at `examples/grabs/src/lib.rs` line 281; `GamepadButton` at line 294 |  |
| [`hopper`](examples/hopper.md) | `Gamepad` at `examples/hopper/src/lib.rs` line 209; `GamepadButton` at line 250 |  |
| [`jukebox`](audio.md#the-jukebox-example) | `Gamepad` at `examples/jukebox/src/lib.rs` line 181; `GamepadButton` at line 201 |  |
| [`launches`](assets.md#the-launches-example) | `Gamepad` at `examples/launches/src/lib.rs` line 184; `GamepadButton` at line 196 |  |
| [`layers`](animation.md#the-layers-example) | `Gamepad` at `examples/layers/src/lib.rs` line 198; `GamepadButton` at line 209 |  |
| [`ledges`](climbing.md#the-ledges-example) | `Gamepad` at `examples/ledges/src/lib.rs` line 286; `GamepadButton` at line 308 |  |
| [`levels`](levels.md#the-levels-example) | `Gamepad` at `examples/levels/src/lib.rs` line 424; `GamepadButton` at line 453 |  |
| [`menu`](ui.md#the-menu-example) | `Gamepad` at `examples/menu/src/lib.rs` line 349; `GamepadButton` at line 358 |  |
| [`motor`](characters.md#the-motor-example) | `Gamepad` at `examples/motor/src/lib.rs` line 436; `GamepadButton` at line 449 |  |
| [`music`](audio.md#the-music-example) | `Gamepad` at `examples/music/src/lib.rs` line 60; `GamepadButton` at line 63 |  |
| [`players`](#the-players-example) | `Gamepad` at `examples/players/src/lib.rs` line 236; `GamepadButton` at line 152; `DeadZone` at line 157 |  |
| [`puppet`](animation.md#the-puppet-example) | `Gamepad` at `examples/puppet/src/lib.rs` line 135; `GamepadButton` at line 154 |  |
| [`quads`](getting-started.md#the-quads-example) | `Gamepad` at `examples/quads/src/lib.rs` line 123; `GamepadButton` at line 141 |  |
| [`rally`](examples/rally.md) | `Gamepad` at `examples/rally/src/lib.rs` line 267; `GamepadButton` at line 275 |  |
| [`scene`](examples/scene.md) | `Gamepad` at `examples/scene/src/lib.rs` line 175; `GamepadButton` at line 196 |  |
| [`screens`](ui.md#the-screens-example) | `Gamepad` at `examples/screens/src/lib.rs` line 770; `GamepadButton` at line 310 |  |
| [`sparks`](particles.md#the-sparks-example) | `Gamepad` at `examples/sparks/src/lib.rs` line 122; `GamepadButton` at line 140 |  |
| [`sprites`](2d.md#the-sprites-example) | `Gamepad` at `examples/sprites/src/lib.rs` line 163 |  |
| [`stress`](measuring.md#the-stress-example) | `Gamepad` at `examples/stress/src/lib.rs` line 126; `GamepadButton` at line 159 |  |
| [`sweeps`](collision.md#the-sweeps-example) | `Gamepad` at `examples/sweeps/src/lib.rs` line 283 |  |
| [`targets`](aim.md#the-targets-example) | `Gamepad` at `examples/targets/src/lib.rs` line 348; `GamepadButton` at line 392 |  |
| [`tiles`](examples/tiles.md) | `Gamepad` at `examples/tiles/src/lib.rs` line 582; `GamepadButton` at line 603 |  |
| [`tweens`](time.md#the-tweens-example) | `Gamepad` at `examples/tweens/src/lib.rs` line 309; `GamepadButton` at line 313 |  |
| [`walker`](characters.md#the-walker-example) | `Gamepad` at `examples/walker/src/lib.rs` line 341; `GamepadButton` at line 351 |  |

#### Cost and limits

- Console status: reading one controller's buttons and sticks is **run on a real
  PlayStation 2**. The dead zone and button pressures are built for the console, not
  run on one yet.
- Read once a frame for the two ports, before the game's systems. Only what changed is
  written to the `Gamepad`, so a controller nobody touches costs a comparison.
- The plugin does not add Bevy's `InputPlugin`: `GamepadSettings` changes nothing, and
  of Bevy's gamepad messages only `GamepadConnectionEvent` and `GamepadRumbleRequest`
  are sent.
- No multitap, and no controllers other than the standard pad.

#### Guide and reference

- Guide: [Input](input.md), [Buttons](#buttons),
  [A dead zone for the sticks](#a-dead-zone-for-the-sticks),
  [Pressure-sensitive buttons](#pressure-sensitive-buttons)
- Reference: [`Controllers`](reference.md#controllers),
  [`DeadZone`](reference.md#deadzone), [`Port`](reference.md#port)
- Related features: [Keyboard and mouse as the controller](#keyboard-and-mouse-as-the-controller),
  [A second controller](#a-second-controller-1), [An action map](#an-action-map-1),
  [Rumble](#rumble-1)

### Keyboard and mouse as the controller

#### What it is

Games read only the controller. In a browser and in the window of the PC build, the
keyboard and the mouse imitate the controller in port 1: pressing Space is exactly
pressing ✕. The layout is fixed and the same for every game.

#### Turn it on

Nothing in the game. Run it in the PC's window or on the web page, and click the
picture to hand it the mouse.

#### Smallest example

```sh
./x pc <game> --run       # a window: keyboard, mouse and sound
./x web <game> --run      # a page in the browser
```

#### Settings and defaults

The layout cannot be changed. Keys are named by where they are on the keyboard, not by
what is printed on them.

| Controller | Keyboard and mouse |
|---|---|
| Left stick | W A S D, at full tilt |
| Right stick | Mouse movement; it springs back to the centre when the mouse stops |
| D-pad | Arrow keys |
| △, □, ○, ✕ | F, C, V, Space: laid out like the controller's diamond |
| L1, R1 | Q, E |
| L2, R2 | Right mouse button, left mouse button |
| L3, R3 | Left Shift, middle mouse button |
| SELECT, START | Tab, Enter |
| (not a button) | Escape gives the mouse back; F1 starts the game again playing by itself |

#### Blender properties

None: this is set in code.

#### Example program

None yet. Every example that reads the controller can be played this way in the window
and on the page; none is about the keyboard itself.

#### Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

#### Cost and limits

- Console status: not for the console. This is the PC build's window and the web page.
- A steady 16 pixels of mouse movement a frame is full tilt of the right stick. No dead
  zone is added: the game's own applies as for a pad.
- The keyboard and mouse are always port 1 and count as a controller that is plugged in.
- The PC's window cannot hold the pointer inside it: at the edge of the screen the
  mouse stops turning the stick. A gamepad is not read in the window yet.
- In a browser a real gamepad is port 1 too, together with the keyboard and mouse.
- In a test or a plain PC build there is no controller at all.
- A game cannot read a key as a key: only the controller it imitates.

#### Guide and reference

- Guide: [Input: Keyboard and mouse](#keyboard-and-mouse),
  [The three platforms](#the-three-platforms)
- Reference: [`Port`](reference.md#port), [`self_play`](reference.md#self_play)
- Related features: [The controller](#the-controller),
  [A window on the PC build](PLATFORMS.md#a-window-on-the-pc-build),
  [Recorded input and games that play by themselves](#recorded-input-and-games-that-play-by-themselves)

### A second controller

#### What it is

Each plugged-in controller is an entity with a `Gamepad`. The entity also has a
`Port`, which says which socket it is in, so a game for two players knows whose
buttons it is reading.

#### Turn it on

Nothing to switch on: the plugin reads both ports in every game. Query for
[`Port`](reference.md#port) beside `Gamepad`.

#### Smallest example

```rust
use bevy_ps2::Port;

fn read(gamepads: Query<(&Gamepad, &Port)>) {
    for (gamepad, port) in &gamepads {
        if *port == Port::TWO && gamepad.just_pressed(GamepadButton::Start) {
            /* player 2 joins */
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Port::ONE`, `Port::TWO` | | The two sockets, as the console numbers them; inside, `Port(0)` and `Port(1)` |
| `gamepads.iter().next()` | | Whichever controller is plugged in: enough for a game for one player |
| `GamepadConnectionEvent` | | Bevy's message for plugging in and pulling out, one for each controller |
| `actions.player(port)` | | With an [action map](#an-action-map-1), actions are asked for per port |
| `controllers.set_dead_zone(port, zone)` | `DeadZone::NONE` | A dead zone per port |

#### Blender properties

None: this is set in code.

#### Example program

- [`players`](#the-players-example): two controllers, each moving a square of their
  own, driven by recorded input.

#### Used in

Every example in which `Port` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Port` at `examples/aim/src/lib.rs` line 308 |  |
| [`cameras`](camera.md#the-cameras-example) | `Port` at `examples/cameras/src/lib.rs` line 226 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Port` at `examples/debugs/src/script.rs` line 214 |  |
| [`gleamway`](examples/gleamway.md) | `Port` at `examples/gleamway/src/demo.rs` line 217 |  |
| [`menu`](ui.md#the-menu-example) | `Port` at `examples/menu/src/lib.rs` line 169 |  |
| [`motor`](characters.md#the-motor-example) | `Port` at `examples/motor/src/lib.rs` line 336 |  |
| [`players`](#the-players-example) | `Port` at `examples/players/src/lib.rs` line 157 |  |
| [`screens`](ui.md#the-screens-example) | `Port` at `examples/screens/src/lib.rs` line 365 |  |
| [`walker`](characters.md#the-walker-example) | `Port` at `examples/walker/src/lib.rs` line 284 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Two controllers at most: the multitap is not supported.
- The entity stays, without its `Gamepad`, while the controller is out, so
  `Query<&Port>` still knows whose event it is.
- In a browser the keyboard, the mouse and the first gamepad are port 1; a second
  gamepad is port 2. The PC's window has port 1 only, from the keyboard and mouse.
- On a PC, in a test, the controllers are recordings.
- No split screen.

#### Guide and reference

- Guide: [Input: A second controller](#a-second-controller)
- Reference: [`Port`](reference.md#port), [`Controllers`](reference.md#controllers)
- Related features: [The controller](#the-controller), [An action map](#an-action-map-1),
  [Rumble](#rumble-1), [Recorded input and games that play by themselves](#recorded-input-and-games-that-play-by-themselves)

### Rumble

#### What it is

A controller has two motors. Bevy's own request drives them: the game sends a
`GamepadRumbleRequest` for the controller's entity, with a strength and a length of
time, and the rumble ends by itself.

#### Turn it on

Nothing to switch on: the plugin answers `GamepadRumbleRequest` in every game. Write
the message.

#### Smallest example

```rust
use bevy_input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use core::time::Duration;

fn bump(mut rumbles: MessageWriter<GamepadRumbleRequest>,
        gamepads: Query<(Entity, &Port), With<Gamepad>>) {
    for (gamepad, port) in &gamepads {
        if *port == Port::ONE {
            rumbles.write(GamepadRumbleRequest::Add {
                gamepad,
                duration: Duration::from_millis(200),
                intensity: GamepadRumbleIntensity { strong_motor: 0.6, weak_motor: 1.0 },
            });
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `strong_motor` | | The large motor, a strength from 0 to 1 |
| `weak_motor` | | The small motor, which is only on or off: any value above 0 switches it on |
| `duration` | | How long; the rumble ends by itself |
| `GamepadRumbleRequest::Stop { gamepad }` | | Ends every rumble of that controller |
| `controllers.rumble(port)` | | What the motors were last asked to do: small motor on, large motor's strength (0 to 255) |

#### Blender properties

None: this is set in code.

#### Example program

- [`players`](#the-players-example): a button shakes that player's controller for a
  moment.

#### Used in

Every example in which `GamepadRumbleRequest` or `.rumble` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`players`](#the-players-example) | `GamepadRumbleRequest` at `examples/players/src/lib.rs` line 234; `.rumble` at line 208 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Several rumbles at once add up: four per controller; a fifth replaces the one that
  would end first.
- The motors stop when the controller is pulled out and when the game ends, whether by
  `AppExit`, a finished test or a panic.
- The first rumble after a controller is plugged in starts a few frames late.
- In a browser the request goes to the gamepad if it can vibrate. The keyboard, the
  mouse and the PC build ignore it.

#### Guide and reference

- Guide: [Input: Rumble](#rumble)
- Reference: [`Controllers`](reference.md#controllers), [`Port`](reference.md#port)
- Related features: [The controller](#the-controller),
  [A second controller](#a-second-controller-1), [Camera shake](camera.md#camera-shake)

### An action map

#### What it is

A game that asks "is ✕ pressed?" everywhere cannot let the player choose another
button. With the action map the game names what a player can do, binds each of those
to buttons, sticks or d-pad directions in one place, and from then on reads actions.

#### Turn it on

Bind something on the [`Actions`](reference.md#actions) resource, which every game
has. The map is worked out once a frame only in a game that binds something: a game
that binds nothing has none of its code.

#### Smallest example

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

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Action(n)` | | One thing a player can do, by number: 0 to 15 |
| `actions.bind(action, binding)` | no bindings | Adds a binding for both players; up to four per action and player |
| `actions.player(port)` | | That player's [`ActionMap`](reference.md#actionmap), to read |
| `pressed`, `just_pressed`, `just_released` | | Held; went down this frame; came up this frame |
| `value(action)`, `axis(action)` | | The action as one number, or as a direction of length up to 1 |
| `player_mut(port).rebind(action, binding)` | | Makes this the action's only binding, for one player: what an options screen does |
| `unbind`, `clear`, `bindings(action)` | | The smaller steps, and the list for the screen |

The kinds of [`Binding`](reference.md#binding) are `Button`, `Pair`, `Axis`,
`Positive`, `Negative`, `LeftStick`, `RightStick` and `Dpad`.

#### Blender properties

None: this is set in code.

#### Example program

- [`players`](#the-players-example): two players read by actions; one swaps a button
  while playing, for that player only.
- [`gleamway`](examples/gleamway.md): a whole game read through actions.

#### Used in

Every example in which `Actions`, `ActionMap`, `Action` or `Binding` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Actions` at `examples/gleamway/src/lib.rs` line 381; `Action` at line 73; `Binding` at line 418 |  |
| [`players`](#the-players-example) | `Actions` at `examples/players/src/lib.rs` line 145; `Action` at line 44; `Binding` at line 150 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A fixed size: two players, 16 actions (`Actions::MAX_ACTIONS`), four bindings per
  action and player (`Actions::MAX_BINDINGS`). It allocates nothing.
- When an action has several bindings, the one pushed furthest counts.
- A player without a controller has every action let go.
- The engine does not save bindings: keeping a player's choice is the game's.

#### Guide and reference

- Guide: [Input: An action map](#an-action-map)
- Reference: [`Actions`](reference.md#actions), [`ActionMap`](reference.md#actionmap),
  [`Action`](reference.md#action), [`Binding`](reference.md#binding)
- Related features: [The controller](#the-controller),
  [A second controller](#a-second-controller-1), [Menus](ui.md#menus)

### Recorded input and games that play by themselves

#### What it is

A `Recording` is what a controller did, frame by frame. Played in place of the
controller in a port, it drives a game the same way on every run and on all three
platforms: the game cannot tell. One switch, `self_play()`, says whether the game may
start such a script, or whether a person is playing.

#### Turn it on

Call `play` on the [`Controllers`](reference.md#controllers) resource with a
[`Recording`](reference.md#recording). It costs nothing until a game asks for it.

#### Smallest example

```rust
use bevy_ps2::{Controllers, Port, Recording};

fn start_demo(mut controllers: ResMut<Controllers>) {
    let script = Recording::new()
        .wait(10)                              // nothing for 10 frames
        .stick(1.0, 0.0, 30)                   // left stick right for 30
        .hold(GamepadButton::South, 1);        // a tap on ✕
    controllers.play(Port::ONE, script);
}

app.add_systems(Startup, start_demo.run_if(bevy_ps2::self_play));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `wait`, `hold`, `hold_all`, `stick`, `state`, `unplugged` | | The steps of a script, each for a number of frames |
| `controllers.play(port, recording)` | | Plays it from the next frame until it ends; then the real controller is back |
| `playing(port)`, `stop_playing(port)` | | Whether it still runs; ends it early |
| `controllers.record(port, frames)` | | Starts recording a real controller, with room for `frames` frames |
| `stop_recording(port)` | `None` | Ends it and hands the `Recording` over |
| `save(path)`, `Recording::load(path)`, `to_bytes()`, `from_bytes(..)` | | For a file |
| `bevy_ps2::self_play()` | true on the console and in every test; false in the PC's window and on the web page | May the game play by itself? |
| `bevy_ps2::self_play_asked()` | `false` | True only after the player pressed F1 or **Play by itself** |

#### Blender properties

None: this is set in code.

#### Example program

- [`players`](#the-players-example): a recording written in code plays in place of
  both controllers.
- [`screens`](ui.md#the-screens-example): the menus worked by a recording.
- [`walker`](characters.md#the-walker-example): a character and its camera played by a recording.
- [`gleamway`](examples/gleamway.md): a whole game that plays itself, and asks
  `self_play_asked`.

#### Used in

Every example in which `Recording` or `self_play` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Recording` at `examples/aim/src/lib.rs` line 302; `self_play` at line 281 |  |
| [`aim-targets`](aim.md#the-aim-targets-example) | `self_play` at `examples/aim-targets/src/lib.rs` line 221 |  |
| [`auto-lod`](lod.md#the-auto-lod-example) | `self_play` at `examples/auto-lod/src/lib.rs` line 189 |  |
| [`bricks`](examples/bricks.md) | `self_play` at `examples/bricks/src/lib.rs` line 242 |  |
| [`bumps`](collision.md#the-bumps-example) | `self_play` at `examples/bumps/src/lib.rs` line 376 |  |
| [`cameras`](camera.md#the-cameras-example) | `Recording` at `examples/cameras/src/lib.rs` line 316; `self_play` at line 313 |  |
| [`climb`](climbing.md#the-climb-example) | `self_play` at `examples/climb/src/lib.rs` line 280 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Recording` at `examples/debugs/src/script.rs` line 92; `self_play` at `examples/debugs/src/lib.rs` line 185 |  |
| [`echoes`](audio.md#the-echoes-example) | `self_play` at `examples/echoes/src/lib.rs` line 181 |  |
| [`embers`](particles.md#the-embers-example) | `self_play` at `examples/embers/src/lib.rs` line 476 |  |
| [`extras`](models.md#the-extras-example) | `self_play` at `examples/extras/src/lib.rs` line 357 |  |
| [`feet`](ik.md#the-feet-example) | `self_play` at `examples/feet/src/lib.rs` line 258 |  |
| [`fog`](effects.md#the-fog-example) | `self_play` at `examples/fog/src/lib.rs` line 260 |  |
| [`forage`](examples/forage.md) | `self_play` at `examples/forage/src/lib.rs` line 309 |  |
| [`gallery`](examples/gallery.md) | `self_play` at `examples/gallery/src/lib.rs` line 177 |  |
| [`gleamway`](examples/gleamway.md) | `Recording` at `examples/gleamway/src/demo.rs` line 61; `self_play` at line 206 |  |
| `grabs` | `self_play` at `examples/grabs/src/lib.rs` line 288 |  |
| [`hopper`](examples/hopper.md) | `self_play` at `examples/hopper/src/lib.rs` line 222 |  |
| [`jukebox`](audio.md#the-jukebox-example) | `self_play` at `examples/jukebox/src/lib.rs` line 183 |  |
| [`lantern`](lighting.md#the-lantern-example) | `self_play` at `examples/lantern/src/lib.rs` line 418 |  |
| [`layers`](animation.md#the-layers-example) | `self_play` at `examples/layers/src/lib.rs` line 201 |  |
| [`ledges`](climbing.md#the-ledges-example) | `self_play` at `examples/ledges/src/lib.rs` line 288 |  |
| [`levels`](levels.md#the-levels-example) | `self_play` at `examples/levels/src/lib.rs` line 450 |  |
| `lod-props` | `self_play` at `examples/lod-props/src/lib.rs` line 351 |  |
| [`menu`](ui.md#the-menu-example) | `Recording` at `examples/menu/src/lib.rs` line 163; `self_play` at line 143 |  |
| [`mist`](effects.md#the-mist-example) | `self_play` at `examples/mist/src/lib.rs` line 281 |  |
| [`motor`](characters.md#the-motor-example) | `Recording` at `examples/motor/src/lib.rs` line 119; `self_play` at line 389 |  |
| [`players`](#the-players-example) | `Recording` at `examples/players/src/lib.rs` line 94; `self_play` at line 161 |  |
| [`puppet`](animation.md#the-puppet-example) | `self_play` at `examples/puppet/src/lib.rs` line 144 |  |
| [`screens`](ui.md#the-screens-example) | `Recording` at `examples/screens/src/lib.rs` line 310; `self_play` at line 279 |  |
| [`sparks`](particles.md#the-sparks-example) | `self_play` at `examples/sparks/src/lib.rs` line 125 |  |
| [`stress`](measuring.md#the-stress-example) | `self_play` at `examples/stress/src/lib.rs` line 127 |  |
| `surfaces` | `self_play` at `examples/surfaces/src/lib.rs` line 358 |  |
| [`sweeps`](collision.md#the-sweeps-example) | `self_play` at `examples/sweeps/src/lib.rs` line 291 |  |
| [`targets`](aim.md#the-targets-example) | `self_play` at `examples/targets/src/lib.rs` line 353 |  |
| [`tiles`](examples/tiles.md) | `self_play` at `examples/tiles/src/lib.rs` line 405 |  |
| [`tweens`](time.md#the-tweens-example) | `self_play` at `examples/tweens/src/lib.rs` line 310 |  |
| [`walker`](characters.md#the-walker-example) | `Recording` at `examples/walker/src/lib.rs` line 117; `self_play` at line 315 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A recording replays the controller, not the game: the game does the same only if
  everything else it depends on is the same.
- Button pressures are not recorded: a played-back button reads 1.
- Recording sets aside 10 bytes per frame of room when it starts.
- A web page cannot write files, so it cannot save a recording.
- `self_play` does not change while a game runs.

#### Guide and reference

- Guide: [Input: Recorded input for tests](#recorded-input-for-tests),
  [Games that play by themselves](#games-that-play-by-themselves),
  [Testing a game: Scripted and recorded input](testing.md#scripted-and-recorded-input)
- Reference: [`Recording`](reference.md#recording),
  [`RecordingError`](reference.md#recordingerror), [`Controllers`](reference.md#controllers),
  [`self_play`](reference.md#self_play), [`self_play_asked`](reference.md#self_play_asked)
- Related features: [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere),
  [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame), [The controller](#the-controller)

## The examples of this chapter

### The `gamepad` example

#### What it shows

The controller without Bevy: a square moved with the d-pad or the left stick. Its checks
work with or without a controller plugged in.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gamepad --run` |
| In a browser | `./x web gamepad --run` |
| On a console | `./x ps2 gamepad --release --run` |
| Its checks | `./x pc gamepad --test`, `./x web gamepad --test`, `./x ps2 gamepad --release --test` |

#### Controls

D-pad or left stick: move the square. Cross, Circle, Triangle, Square: change its colour.

#### What it checks

3 checks in a run on a PC (`./x pc gamepad --test`); the program prints each with `ok` or
`FAIL`:

- drivers load
- port 0 opens
- driver reports no fault

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 16 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`, `ps2-pad`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/gamepad/src/lib.rs`.

#### See also

- Guide: [Without Bevy](#without-bevy)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `players` example

#### What it shows

Two players, two controllers: each moves a square of their own. It is the example to read
for a second controller, an action map, rumble, pressure, a dead zone and input played
back from a recording.

#### Picture

![The example players on screen](images/examples/players.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc players --run` |
| In a browser | `./x web players --run` |
| On a console | `./x ps2 players --release --run` |
| Its checks | `./x pc players --test`, `./x web players --test`, `./x ps2 players --release --test` |

#### Controls

Left stick or d-pad: move. Cross: hop. Circle: rumble. START: swap Cross and Triangle. A
second controller is player 2. In a test and on a console a recording plays the first
seconds.

#### What it checks

15 checks (`./x pc players --test`); the program prints each with `ok` or `FAIL`:

- both controllers are gamepads, each with its port
- player 1 went right on the stick and down on the d-pad
- player 2 went left on the d-pad and up on the stick
- a stick inside the dead zone moves nothing
- a held button is one hop, a second press another
- after the swap player 2 hops on the other button only
- the swap left player 1's bindings alone
- player 2 plugged in late, was pulled out once and came back
- a pressed button without pressure reads 1
- the rumble reaches player 1's motors and nobody else's
- the stand-in for the controller got the same request
- the rumble stops when its time is up
- what was recorded is what was played
- both recordings are still playing in their last frame
- player 2's square is drawn where it stands

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 172 |
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 181 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 99 |
| [The controller](#the-controller) | `Gamepad` at `src/lib.rs` line 236; `GamepadButton` at line 152; `DeadZone` at line 157 |
| [A second controller](#a-second-controller-1) | `Port` at `src/lib.rs` line 157 |
| [Rumble](#rumble-1) | `GamepadRumbleRequest` at `src/lib.rs` line 234; `.rumble` at line 208 |
| [An action map](#an-action-map-1) | `Actions` at `src/lib.rs` line 145; `Action` at line 44; `Binding` at line 150 |
| [Recorded input and games that play by themselves](#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 94; `self_play` at line 161 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 311 |
- **Engine types:** [`Action`](reference.md#action),
  [`Actions`](reference.md#actions), [`Binding`](reference.md#binding),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Controllers`](reference.md#controllers), [`DeadZone`](reference.md#deadzone),
  [`Display`](reference.md#display), [`Port`](reference.md#port),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Recording`](reference.md#recording), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`, `ps2-pad`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/players/src/lib.rs`.

#### See also

- Guide: [A second controller](#a-second-controller)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
