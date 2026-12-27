# Input

The controller in port 1 is a Bevy `Gamepad`: `Ps2Plugin` reads it at the start of every
frame and feeds Bevy's own input systems, so game code is ordinary Bevy. The one in
port 2 is a second `Gamepad`.

On this page: [buttons](#buttons) · [keyboard and mouse](#keyboard-and-mouse) ·
[the three platforms](#the-three-platforms) ·
[games that play by themselves](#games-that-play-by-themselves) ·
[a second controller](#a-second-controller) · [an action map](#an-action-map) ·
[input as a component](#input-as-a-component-actionstate) ·
[rumble](#rumble) · [a dead zone for the sticks](#a-dead-zone-for-the-sticks) ·
[pressure-sensitive buttons](#pressure-sensitive-buttons) ·
[recorded input for tests](#recorded-input-for-tests) · [without Bevy](#without-bevy).

**Not run on a console yet:** the second controller, rumble, pressure, the dead zone
and input as a component (`ActionState`) were written and tested on PC and web. Reading
one controller's buttons and sticks is as it was, and that has run on a console.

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
closes the window. The window cannot hold the pointer inside it, so while the game has
the mouse (and its window is in front) the cursor is put back at the window's centre
whenever it wanders far from it, and only your movement counts: on macOS and Windows the
mouse turns the stick without end, as on the web page. On Linux the cursor is not moved,
so at the edge of the screen the mouse stops turning the stick; move it back. A gamepad
is not read in the window yet.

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
port. With a [`PlayerInput`](#input-as-a-component-actionstate) on each player's entity
the port is said once, and the entity carries its own input.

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

## Input as a component: ActionState

`actions.player(Port::ONE)` asks a *port*. Most of a game asks about a *character*:
does this fighter attack, where does this one want to go. With two components the
answer is on the entity, and the same systems serve a player, a second player, a
guard the game steers and a replay.

- [`PlayerInput(port)`](reference.md#playerinput) says which controller drives the
  entity.
- [`ActionState`](reference.md#actionstate) is the entity's actions this frame. The
  engine fills it from that port's part of the action map before `Update`. On an
  entity without a `PlayerInput` the game writes it.

**1. Bind the actions** as in [An action map](#an-action-map). Nothing changes there.

**2. Put a `PlayerInput` on what a player drives.** It brings the `ActionState` with it.

```rust
use bevy_ps2::{ActionState, PlayerInput, Port};

commands.spawn((Fighter, PlayerInput(Port::ONE)));
commands.spawn((Fighter, PlayerInput(Port::TWO)));
```

**3. Read the entity's actions**, in any system from `Update` on. One system for every
fighter, whoever plays it:

```rust
fn fight(mut fighters: Query<(&ActionState, &mut Fighter)>) {
    for (actions, mut fighter) in &mut fighters {
        if actions.just_pressed(ATTACK) { fighter.swing(); }     // this frame only
        if actions.pressed(BLOCK) { fighter.block(); }           // while held
        fighter.lean = actions.axis(MOVE).x;                     // Vec2, up is +y
    }
}
```

`pressed`, `just_pressed`, `just_released`, `value` and `axis` mean what they mean on
the [action map](#an-action-map), binding by binding. Two more questions need a memory,
and the component has one:

| Question | |
|---|---|
| `held(action) -> f32` | For how many seconds it has been down: 0 in the frame it goes down, then growing. In the frame it comes up (`just_released`) it is how long it was held in all; after that 0 |
| `pressed_within(action, seconds) -> bool` | It went down in this frame or in the `seconds` before, and the press has not been used: a *buffered* press |
| `consume(action)` | Uses the press up: `pressed_within` is false until the next press |

**A charged shot** is `held` read when the button comes up:

```rust
if actions.just_released(FIRE) {
    let power = (actions.held(FIRE) / 1.5).min(1.0);   // full after a second and a half
    shoot(power);
}
```

**A buffered attack**: pressed during the last frames of another move, it still comes.
Without the buffer the player must hit the exact frame.

```rust
fn attack(mut fighters: Query<(&mut ActionState, &mut Fighter)>) {
    for (mut actions, mut fighter) in &mut fighters {
        if fighter.can_attack() && actions.pressed_within(ATTACK, 0.2) {
            actions.consume(ATTACK);   // or the same press attacks again next frame
            fighter.swing();
        }
    }
}
```

### A character that walks by its actions: MoveFromAction

[`MoveFromAction`](reference.md#movefromaction) writes the entity's
[`MoveIntent`](collision.md#moving-by-intent-components) from its `ActionState` every
frame, and the engine walks the intent. A player on foot is then four components and
no system:

```rust
use bevy_ps2::{FaceMovement, MoveFromAction, MoveRelativeTo};

let player = commands
    .spawn((
        PlayerInput(Port::ONE),
        MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH).buffer(0.15),
        FaceMovement::default(),               // turns the way it goes
        Transform::from_translation(start),
    ))
    .id();
commands.entity(player).insert(MoveRelativeTo(camera));   // stick up = away from the camera
```

| | |
|---|---|
| `MoveFromAction::new(stick)` | The action whose `axis` is where the character wants to go (bound to a stick, the d-pad or both) |
| `.run(action)`, `.crouch(action)` | Held: run, crouch. Left out: never |
| `.jump(action)` | Pressed: jump, if the feet are on the ground |
| `.buffer(seconds)` | A jump pressed in the air up to this long before landing is made on landing. 0 if left out; 0.1 to 0.2 feels right on foot |

It brings the `ActionState` and the `MoveIntent` (with a `Character`) with it. The
speeds stay the intent's: add `MoveIntent::default().speeds(3.5, 6.0, 2.0)` beside it
for your own. It runs after `Update`, so a system of the game's that also writes
`wish`, `run`, `jump` or `crouch` is overruled; remove the component while the game
drives the intent itself.

### Guards, demos and replays: writing the state

An entity with an `ActionState` and no `PlayerInput` is driven by whoever writes the
state. Everything downstream (your systems, `MoveFromAction`) works as for a player.

```rust
commands.spawn((Guard, MoveFromAction::new(MOVE).jump(JUMP)));   // no PlayerInput

fn guard(player: Single<&Transform, With<Player>>,
         mut guards: Query<(&Transform, &mut ActionState), With<Guard>>) {
    for (at, mut actions) in &mut guards {
        let way = player.translation - at.translation;
        actions.set_axis(MOVE, Vec2::new(way.x, -way.z).normalize_or_zero());
        if way.length() < 2.0 {
            actions.tap(JUMP);                 // down for one frame
        }
    }
}
```

| Write | |
|---|---|
| `press(action)`, `release(action)`, `set_pressed(action, down)` | Down (value 1) until released |
| `tap(action)` | Down for one frame, then let go by itself |
| `set_axis(action, Vec2)` | A direction, as a stick: longer than 1 counts as 1, pressed from half way |
| `set_value(action, f32)` | One number from −1 to 1, as a wheel: pressed from half way |
| `release_all()` | Everything up |

What is written counts **from the start of the next frame** and stays until it is
written again. That is how a controller's press arrives too, and it is why a press is
`just_pressed` for exactly one frame for every system, whatever order they run in. On
an entity that has a `PlayerInput` the controller's reading replaces what was written.

**A replay or a demo** needs nothing new: play a
[`Recording`](#recorded-input-for-tests) on a port and whatever has that
`PlayerInput` does what was recorded.

### Changing who drives

`PlayerInput` can be added, changed and removed while the game runs.

```rust
commands.entity(hero).remove::<PlayerInput>();            // a cut scene: every action is let go
commands.entity(hero).insert(PlayerInput(Port::ONE));     // and back
commands.entity(tank).insert(PlayerInput(Port::ONE));     // the same controller drives the tank too
```

When it is removed every action is let go (one `just_released` for what was held), so
the entity stops until something writes its state. Several entities may have the same
port.

### A player placed in Blender

`PlayerInput` can come from a custom property: a game that says
`app.property::<PlayerInput>("Player")` gets `PlayerInput(Port::ONE)` on every object
with `Player` = 1, and port 2 for 2
([Your own properties as components](BLENDER.md#your-own-properties-as-components)).
`MoveFromAction` names the game's own actions, so it is not made from a property yet:
add it in code to what has a `PlayerInput`.

### When to read the pad or the map instead

| Read | When |
|---|---|
| `ActionState` on the entity | Anything a character does. Several players, characters the game steers, replays, buffered presses, held times |
| `actions.player(port)` | Something that belongs to a player and to no entity: a menu, pausing, an options screen that changes bindings |
| The `Gamepad` itself | What is about the controller and not about an action: "press any button" (`get_just_pressed()`), choosing a new binding, pressure, rumble, plugging in and out; and a game so small that one `gamepads.iter().next()` is all its input |

The three can be mixed: the state is a copy, and reading the map or the pad beside it
changes nothing.

- The state is worked out again every frame, so `Changed<ActionState>` says nothing.
- One `ActionState` is about half a kilobyte (16 actions) and nothing is allocated.
  Filling one is a copy of the port's 16 actions; a game without the component has
  none of the code.
- While the clock stands still (a pause that stops `Time`), edges still arrive and
  `held` does not grow.
- `ActionState::read(&ActionMap)` and `step(seconds)` are the two halves of what the
  engine does each frame, public for a state kept outside the world (a simulation that
  runs ahead, a test).

![examples/actors in the web build: player one in yellow and player two in blue, each on its own controller port and both in the air after a jump, and the green robot the game steers; the words on top say who is on which port and what each is doing](images/actors.png)

`examples/actors` (above, the web build) is all of this: two characters on two ports,
a robot whose state the game writes, a buffered jump beside an unbuffered one, a
character taken from its player and handed to the other. **Not run on a console yet.**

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
