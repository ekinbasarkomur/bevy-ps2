# Two players, an action map, rumble and recorded input

What a game adds once one controller works: a second controller, actions the player can
rebind, the controller's motors, and input that is recorded and played back so that a
game can test itself. The `players` example shows them together.

## A second controller

A game for two players must know whose buttons it is reading. Each plugged-in
controller is an entity with a `Gamepad`, and the entity also has a `Port`, a component
that says which socket it is in: `Port::ONE` or `Port::TWO`, as the console numbers
them (inside, `Port(0)` and `Port(1)`).

Nothing to switch on: the plugin reads both ports in every game. Query for `Port`
beside `Gamepad`. `examples/players` finds the controller of one player like this, to
shake it:

From `examples/players/src/lib.rs`, lines 236-252:

```rust
    gamepads: Query<(Entity, &Port), With<Gamepad>>,
    // ...
        let port = Port(player.0);
        // ...
            && let Some((gamepad, _)) = gamepads.iter().find(|(_, at)| **at == port)
```

`player.0` is 0 or 1, the number the game gave to each square; `Port(player.0)` is that
player's socket; and `find` looks through the plugged-in controllers for the one in it.
To read buttons the same way, put `&Gamepad` in the query's tuple and compare the port:
`if *port == Port::TWO && gamepad.just_pressed(GamepadButton::Start)` is "player 2
pressed START".

Plugging in and pulling out arrive as Bevy's `GamepadConnectionEvent`, one for each
controller. `players` counts them per port:

From `examples/players/src/lib.rs`, lines 196-207:

```rust
    for event in connections.read() {
        // The entity keeps its `Port` while the controller is out.
        let Ok(port) = ports.get(event.gamepad) else {
            continue;
        };
        let counts = if event.connected() {
            &mut log.plugged
        } else {
            &mut log.pulled
        };
        counts[port.0 as usize] += 1;
    }
```

`connections` is a `MessageReader<GamepadConnectionEvent>` and `ports` a `Query<&Port>`.
The entity stays (without its `Gamepad`) while the controller is out, so `Query<&Port>`
still knows whose event it is. This is the place to pause a game and say "plug the
controller back in".

- A game for one player that reads `gamepads.iter().next()` takes whichever controller
  is plugged in. To insist on port 1, look for `Port::ONE`.
- In a browser the keyboard, the mouse and the first gamepad are port 1, a second
  gamepad is port 2. The PC's window has port 1 only, from the keyboard and mouse.
- On a PC, in a test, the controllers are
  [recordings](#recorded-input-for-tests): that is how `players` tests two players
  with nobody there.
- With an [action map](#an-action-map) none of the searching is needed: actions are
  asked for per port.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Port::ONE`, `Port::TWO` | | The two sockets, as the console numbers them; inside, `Port(0)` and `Port(1)` |
| `gamepads.iter().next()` | | Whichever controller is plugged in: enough for a game for one player |
| `GamepadConnectionEvent` | | Bevy's message for plugging in and pulling out, one for each controller |
| `actions.player(port)` | | With an [action map](#an-action-map), actions are asked for per port |
| `controllers.set_dead_zone(port, zone)` | `DeadZone::NONE` | A dead zone per port |

### Try changing

All in `examples/players/src/lib.rs`; watch with `./x pc players --run` and F1.

| Change | What you see | What the checks report |
|---|---|---|
| `let port = Port(player.0);` to `let port = Port::ONE;` in `play` | Both squares obey controller 1 and move together; both counters count player 1's hops | "player 2 went left on the d-pad and up on the stick", "a stick inside the dead zone moves nothing", "after the swap player 2 hops on the other button only", "the rumble reaches player 1's motors and nobody else's", "the stand-in for the controller got the same request" and "player 2's square is drawn where it stands" fail: six of 15 (the two about rumble because both squares ask controller 1's motors, and the strengths add up) |
| `.unplugged(3)` to `.wait(3)` in `scripts` | Nothing different on screen: player 2 is just never pulled out | "player 2 plugged in late, was pulled out once and came back" fails |
| `.unplugged(6)` to `.wait(6)` in `scripts` | Nothing different on screen: player 2 is there from the first frame | all 15 checks still pass: the check counts one plugging-in for player 2 either way, so it does not prove the "late" |
| `set_dead_zone(Port::TWO, ...` to `Port::ONE` | The dead zone is now player 1's: player 2's square creeps two pixels in frames 44 to 48 | "a stick inside the dead zone moves nothing" and "player 2 went left on the d-pad and up on the stick" fail |
| Run it in the PC's window and do not press F1 | Only the yellow square can be moved: the window has port 1 only, and player 2's counter stays at 0 | No checks run in a window |

### Common mistakes

- **Player 2 moves player 1's character**: the system reads `gamepads.iter().next()`
  or never compares the `Port`.
- **The order of the query is taken for the order of the ports**: it is not promised.
  Compare `Port`.
- **Player 2 cannot be tested on a PC**: the window has one controller. Play a
  recording on `Port::TWO`, or use two gamepads in a browser.
- **A connection event for an entity without a `Gamepad`**: that is the pulled-out
  controller. Ask `Query<&Port>`, not `Query<&Gamepad>`.

### Used in

Every example in which `Port` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../aim/assist.md#the-aim-example) | `Port` at `examples/aim/src/lib.rs` line 308 | Says where its recording plays: port 1 |
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | `Port` at `examples/cameras/src/lib.rs` line 226 | Tells the cameras whose right stick turns them, and where the recording plays |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `Port` at `examples/debugs/src/script.rs` line 214 | Says where its recording plays: port 1 |
| [`gleamway`](../examples/gleamway.md) | `Port` at `examples/gleamway/src/demo.rs` line 217 | Reads player 1's actions, and plays its demo on port 1 |
| [`menu`](../ui.md#the-menu-example) | `Port` at `examples/menu/src/lib.rs` line 169 | Says where its recording plays: port 1 |
| [`motor`](../characters/intent.md#the-motor-example) | `Port` at `examples/motor/src/lib.rs` line 336 | Gives the follow camera controller 1's right stick; plays its recording there |
| [`players`](#the-players-example) | `Port` at `examples/players/src/lib.rs` line 157 | Two ports: a square, a dead zone, bindings and a recording for each |
| [`screens`](../ui/screens.md#the-screens-example) | `Port` at `examples/screens/src/lib.rs` line 365 | Says where its recording plays: port 1 |
| [`walker`](../characters.md#the-walker-example) | `Port` at `examples/walker/src/lib.rs` line 284 | Gives the follow camera controller 1's right stick; plays its recording there |

### What it costs

- Console status: **built for the console, not run on one yet**.
- Two controllers at most: the multitap is not supported.
- No split screen.

## An action map

A game that asks "is ✕ pressed?" everywhere cannot let the player choose another
button. With the action map the game names what a player can *do*, binds each of those
to buttons, sticks or d-pad directions in one place, and from then on reads actions.
`examples/players` does all four steps.

**1. Name the actions.** An action is a number from 0 to 15; give each a constant.

From `examples/players/src/lib.rs`, lines 43-47:

```rust
/// What a player can do. The numbers only have to differ.
const MOVE: Action = Action(0);
const HOP: Action = Action(1);
const BUMP: Action = Action(2);
const SWAP: Action = Action(3);
```

**2. Bind them**, once, in a `Startup` system. `Actions` is a resource the plugin adds
(a game takes it as `mut actions: ResMut<Actions>`). `bind` adds to what an action has,
for both players; up to four bindings each.

From `examples/players/src/lib.rs`, lines 149-154:

```rust
    // The same bindings for both players to start with.
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(HOP, Binding::Button(GamepadButton::South));
    actions.bind(BUMP, Binding::Button(GamepadButton::East));
    actions.bind(SWAP, Binding::Button(GamepadButton::Start));
```

`MOVE` has two bindings, so the stick or the d-pad moves.

**3. Read them**, per player, in any system from `Update` on.

From `examples/players/src/lib.rs`, lines 242-250:

```rust
        let me = actions.player(port);

        let place = at.translation.truncate() + me.axis(MOVE) * SPEED;
        at.translation = place.clamp(-limit, limit).extend(1.0);
        // 1 for a pressed button, or how hard it is pressed where the controller says.
        quad.size.y = SIZE * (1.0 + me.value(HOP));
        if me.just_pressed(HOP) {
            log.hops[player.0 as usize] += 1;
        }
```

- `actions.player(port)` is that player's map, an `ActionMap`.
- `axis(MOVE)` is a `Vec2` of length up to 1 with up positive: a direction.
- `value(HOP)` is one number: 0 when let go, 1 when pressed (or the
  [pressure](../input.md#pressure-sensitive-buttons)).
- `just_pressed(HOP)` is true for one frame; `pressed` and `just_released` are there
  too.

**4. Change a binding while the game runs**, from an options screen: for one player
with `player_mut`, without touching the other. In `players`, START swaps that player's
hop between ✕ and △:

From `examples/players/src/lib.rs`, lines 263-273:

```rust
        if me.just_pressed(SWAP) {
            // What an options screen does: this player's hop moves to the other button.
            let now = Binding::Button(GamepadButton::South);
            let other = Binding::Button(GamepadButton::North);
            let next = if me.bindings(HOP).any(|binding| binding == now) {
                other
            } else {
                now
            };
            actions.player_mut(port).rebind(HOP, next);
        }
```

`rebind` replaces all of an action's bindings by one; `bind`, `unbind` and `clear` do
the smaller steps, and `bindings(action)` lists them for the screen. To let the player
press the button they want, look through the `Gamepad`'s `get_just_pressed()` in the
options screen and bind what turns up. The engine does not save bindings: keeping a
player's choice (in a [save](../saves.md), say) is the game's.

A whole game read through actions, `examples/gleamway`, uses two more kinds of binding
for its camera:

From `examples/gleamway/src/lib.rs`, lines 422-428:

```rust
    // L1 and R1 swing the camera too, at a steady speed: on a keyboard they are Q and E,
    // beside the mouse that is the right stick.
    actions.bind(
        SWING,
        Binding::Pair(GamepadButton::LeftTrigger, GamepadButton::RightTrigger),
    );
    actions.bind(SWING, Binding::Axis(GamepadAxis::RightStickX));
```

`player.value(SWING)` is then −1 to 1 from either: L1 gives −1, R1 gives 1, and the
right stick anything between.

What each kind of binding gives:

| Binding | `pressed` | `value` | `axis` |
|---|---|---|---|
| `Button(b)` | the button is down | 1 (or the [pressure](../input.md#pressure-sensitive-buttons)) | (value, 0) |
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
arrive as the controller in port 1 (see [Keyboard and mouse](../input.md#keyboard-and-mouse)).

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Action(n)` | | One thing a player can do, by number: 0 to 15 |
| `actions.bind(action, binding)` | no bindings | Adds a binding for both players; up to four per action and player. It answers `false` if there was no room |
| `actions.player(port)` | | That player's [`ActionMap`](../reference.md#actionmap), to read |
| `pressed`, `just_pressed`, `just_released` | | Held; went down this frame; came up this frame |
| `value(action)`, `axis(action)` | | The action as one number, or as a direction of length up to 1 |
| `player_mut(port).rebind(action, binding)` | | Makes this the action's only binding, for one player: what an options screen does |
| `unbind`, `clear`, `bindings(action)` | | The smaller steps, and the list for the screen |

The kinds of [`Binding`](../reference.md#binding) are `Button`, `Pair`, `Axis`,
`Positive`, `Negative`, `LeftStick`, `RightStick` and `Dpad`.

### Try changing

All in `examples/players/src/lib.rs`; watch with `./x pc players --run` and F1.

| Change | What you see | What the checks report |
|---|---|---|
| Delete the line `actions.bind(MOVE, Binding::Dpad);` | The d-pad (arrow keys) moves nothing; the stick (W A S D) still does | "player 1 went right on the stick and down on the d-pad", "player 2 went left on the d-pad and up on the stick", "a stick inside the dead zone moves nothing" and "player 2's square is drawn where it stands" fail: the squares end at (−40, 0) and (100, 30) |
| `actions.bind(HOP, Binding::Button(GamepadButton::South));` to `GamepadButton::West` | □ (C) hops, ✕ (Space) does not, until START (Enter) moves the hop to ✕ | "a held button is one hop, a second press another", "after the swap player 2 hops on the other button only", "the swap left player 1's bindings alone" and "a pressed button without pressure reads 1" fail |
| `actions.player_mut(port).rebind(HOP, next);` to `.bind(HOP, next);` | After START both ✕ and △ hop for that player: `bind` adds, `rebind` replaces | "after the swap player 2 hops on the other button only" fails: player 2 has hopped three times |
| The same line to `actions.bind(HOP, next);` | One player's START gives *both* players a second hop button: `Actions::bind` is for both | "after the swap player 2 hops on the other button only" and "the swap left player 1's bindings alone" fail |
| `const SWAP: Action = Action(3);` to `Action(20)` | Nothing different: a number above 15 counts as 15 (`ActionMap::index` in `crates/bevy_ps2/src/actions.rs`), so it is still an action of its own here. It would collide with an `Action(15)` | all 15 checks still pass: no other action has the number 15 |

### Common mistakes

- **An action is never pressed**: nothing is bound to it, or that player has no
  controller. A player without a controller has every action let go.
- **Two actions fire together**: they have the same number.
- **A stick bound as `Axis` is "pressed" too late or too early**: `pressed` of a stick
  or an axis is true from half way (0.5). Compare `value` yourself for another
  threshold.
- **`rebind` for one player changed nothing for the other**: that is what `player_mut`
  is for. `actions.bind` is the one that binds for both.
- **The bindings are gone after a restart**: the engine does not save them.

### Used in

Every example in which `Actions`, `ActionMap`, `Action` or `Binding` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Actions` at `examples/gleamway/src/lib.rs` line 381; `Action` at line 73; `Binding` at line 418 | A whole game read through four actions: move, jump, pause and swing the camera |
| [`players`](#the-players-example) | `Actions` at `examples/players/src/lib.rs` line 145; `Action` at line 44; `Binding` at line 150 | Two players read by actions; one swaps a button while playing, for that player only |

### What it costs

- Console status: **built for the console, not run on one yet**. Not measured on a
  console yet.
- A fixed size: two players, 16 actions (`Actions::MAX_ACTIONS`), four bindings per
  action and player (`Actions::MAX_BINDINGS`). It allocates nothing.
- It is worked out once a frame only in a game that binds something: a game that binds
  nothing has none of its code.

## Rumble

A controller has two motors, a large one and a small one, that shake it: for a hit, an
engine, a landing. Bevy's own request drives them: the game sends a
`GamepadRumbleRequest` for the controller's entity, with a strength and a length of
time, and the rumble ends by itself. Nothing to switch on: the plugin answers the
request in every game.

In `examples/players` the action `BUMP` (○) shakes that player's controller:

From `examples/players/src/lib.rs`, lines 251-262:

```rust
        if me.just_pressed(BUMP)
            && let Some((gamepad, _)) = gamepads.iter().find(|(_, at)| **at == port)
        {
            rumbles.write(GamepadRumbleRequest::Add {
                gamepad,
                duration: RUMBLE,
                intensity: GamepadRumbleIntensity {
                    strong_motor: STRONG,
                    weak_motor: 1.0,
                },
            });
        }
```

- `rumbles` is a `MessageWriter<GamepadRumbleRequest>`, a parameter of the system.
- `gamepad` is the entity of the controller to shake, found by its port as in
  [A second controller](#a-second-controller).
- `RUMBLE` is 100 milliseconds and `STRONG` 0.5 in this example.
- `strong_motor` is the large motor, with a strength from 0 to 1 (the controller takes
  0 to 255). `weak_motor` is the small one, which is only on or off: any value above 0
  switches it on.

More to know:

- A rumble ends by itself when its time is up. Several at once add up (four per
  controller; a fifth replaces the one that would end first).
  `GamepadRumbleRequest::Stop { gamepad }` ends them all.
- The motors stop when the controller is pulled out and when the game ends, whether by
  `AppExit`, a finished test or a panic.
- The first rumble after a controller is plugged in starts a few frames late: that is
  when the controller is told how its motors are driven.
- In a browser the request goes to the gamepad if it can vibrate; the keyboard, the mouse
  and the PC build ignore it.
- `Controllers::rumble(port)` says what the motors were last asked to do, on every
  platform, for meters and tests. `players` reads it to check its own rumble:

From `examples/players/src/lib.rs`, lines 208-208:

```rust
    let motors = [controllers.rumble(Port::ONE), controllers.rumble(Port::TWO)];
```

The plugin carries the requests out in Bevy's `Last` schedule, at the end of the frame,
so a request written in `Update` is passed to the motors in the same frame.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `strong_motor` | | The large motor, a strength from 0 to 1 |
| `weak_motor` | | The small motor, which is only on or off: any value above 0 switches it on |
| `duration` | | How long; the rumble ends by itself |
| `GamepadRumbleRequest::Stop { gamepad }` | | Ends every rumble of that controller |
| `controllers.rumble(port)` | `(false, 0)` | What the motors were last asked to do: small motor on, large motor's strength (0 to 255) |

### Try changing

All in `examples/players/src/lib.rs`. Without a controller that can vibrate there is
nothing to feel, so these are told by the checks and by the line the test prints
(`motors [...] then [...]`).

| Change | What you see | What the checks report |
|---|---|---|
| `Duration::from_millis(100)` to `Duration::from_millis(400)` | The rumble lasts four times as long | "the rumble stops when its time is up" fails: the motors are still on in frame 45 |
| `const STRONG: f32 = 0.5;` to `1.0` | The large motor at full strength: the printed line says `(true, 255)` instead of `(true, 128)` | all 15 checks still pass: `checks` works out what it expects from `STRONG` |
| `weak_motor: 1.0,` to `weak_motor: 0.0,` | The small motor stays off: `(false, 128)` | "the rumble reaches player 1's motors and nobody else's" and "the stand-in for the controller got the same request" fail |
| `.hold(East, 2)` to `.hold(East, 12)` (and the `.wait(15)` after it to `.wait(5)`) | Nothing different: `just_pressed` is true once, so a long press is still one rumble of 100 ms | all 15 checks still pass |
| Press ○ (V) in `./x pc players --run` | Nothing to feel: the keyboard has no motors. The request is still noted (`Pad::set_rumble` in `crates/ps2-pad/src/host.rs`) | No checks run in a window |

### Common mistakes

- **Nothing shakes**: the request names an entity that is not a plugged-in controller
  (the plugin's `rumble` skips it), or the player is on a keyboard.
- **The rumble never ends**: the request is written every frame, with `pressed`. Write
  it once, with `just_pressed`.
- **The small motor does not get weaker**: it cannot. It is on or off.
- **The first rumble of a game is short**: it starts a few frames late after the
  controller is plugged in.

### Used in

Every example in which `GamepadRumbleRequest` or `.rumble` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`players`](#the-players-example) | `GamepadRumbleRequest` at `examples/players/src/lib.rs` line 234; `.rumble` at line 208 | ○ shakes that player's controller for a tenth of a second; the checks read the motors back |

### What it costs

- Console status: **built for the console, not run on one yet**.
- Nothing until a game asks: in a frame without a running rumble the plugin's `rumble`
  system finds nothing to do.

## Recorded input and games that play by themselves

A test has nobody to hold the controller, and neither has a demo in a shop window. A
`Recording` is what a controller did, frame by frame. Played in place of the controller
in a port, it drives a game the same way on every run and on all three platforms: the
game cannot tell. One switch, `self_play()`, says whether the game may start such a
script, or whether a person is playing.

### Recorded input for tests

The PC build and the test runners have no controller. `Controllers::play` feeds a
`Recording` to the game in place of the controller in a port. Buttons, sticks,
`just_pressed`, actions, plugging in and pulling out all happen as if somebody played.

**Written in code**, a script is a chain of steps, each for a number of frames. This is
player 1 of `examples/players`:

From `examples/players/src/lib.rs`, lines 110-121:

```rust
    use GamepadButton::*;
    let one = Recording::new()
        .wait(4) //                     1-4
        .stick(1.0, 0.0, 20) //         5-24   60 pixels to the right
        .wait(2) //                    25-26
        .hold(South, 3) //             27-29   a hop, however long ✕ is held
        .wait(1) //                    30
        .hold(South, 1) //             31      another
        .wait(2) //                    32-33
        .hold(East, 2) //              34-35   rumble
        .wait(15) //                   36-50
        .hold(DPadDown, 10); //        51-60   30 pixels down
```

- `wait(n)`: nothing touched for n frames.
- `stick(x, y, n)`: the left stick held there, −1 to 1, right and up positive.
- `hold(button, n)`: a button held; one frame is a tap. The game sees `just_pressed`
  in the first frame and `just_released` in the frame after the last.
- `hold_all(&[buttons], n)` holds several together, `state(left, right, buttons, n)`
  sets both sticks and buttons at once, and `unplugged(n)` is no controller at all:
  player 2's script in the same function starts with `.unplugged(6)`.

The first step is what the game sees in its first frame. Then the script is played:

From `examples/players/src/lib.rs`, lines 159-166:

```rust
    // The script plays in place of both controllers; player 1's is recorded back.
    let [one, two] = scripts();
    if bevy_ps2::self_play() {
        controllers.record(Port::ONE, one.frames() as usize);
        controllers.play(Port::ONE, one.clone());
        controllers.play(Port::TWO, two);
    }
    commands.insert_resource(Script(one));
```

When the recording ends, the real controller is back; `playing(port)` says whether it
still runs and `stop_playing(port)` ends it early. The `if` around it is the subject of
the [next section](#games-that-play-by-themselves).

A script need not be written as a chain. `examples/menu` builds its recording from a
list of (frame, button) pairs, which is easier to read for a walk through menus:

From `examples/menu/src/lib.rs`, lines 142-170:

```rust
fn script(mut controllers: ResMut<Controllers>) {
    if !bevy_ps2::self_play() {
        return;
    }
    use GamepadButton::{DPadDown, DPadRight, North, South, Start};
    // (frame, button): each is pressed for one frame.
    let presses = [
        (10, DPadDown),
        (20, South),
        // ...
        (170, South),
    ];
    let mut recording = Recording::new();
    for (frame, button) in presses {
        let gap = frame - recording.frames();
        recording = recording.wait(gap).hold(button, 1);
    }
    // Let go, and then the controller is the player's.
    controllers.play(Port::ONE, recording.wait(1));
}
```

**Taken from a player**, for a demo that plays itself or a test of a longer run:
`controllers.record(port, frames)` starts recording what the controller in that port
does, with room for that many frames, and `stop_recording(port)` hands the `Recording`
over. `players` records its own playback (the `record` line above) and compares:

From `examples/players/src/lib.rs`, lines 374-380:

```rust
    let recorded = controllers.stop_recording(Port::ONE);
    t.check(
        "what was recorded is what was played",
        recorded.is_some_and(|recorded| {
            recorded.frames() == CHECK_TICK && recorded.to_bytes() == script.0.to_bytes()
        }),
    );
```

No example writes a recording to a file yet. The calls are
`recording.save("host:demo.pad")` (which is `demo.pad` on the development machine) and,
on a later run, `Recording::load("host:demo.pad")`; or, for a file in the game's
`assets/`, `Recording::from_bytes(&ps2_rt::fs::asset("demo.pad")?)`. `to_bytes()` is
the same data in memory: 8 bytes of heading, then 9 for each stretch of frames in which
nothing changed. Recording takes no memory while it runs (10 bytes are set aside per
frame of room when it starts); frames that do not differ share an entry, so a file is
small: about 30 KB for a minute of real play. A web page cannot write files.

A recording replays the *controller*, not the game: the game does the same only if
everything else it depends on is the same. Move things per frame, or keep the checks
tolerant, where a console's clock could differ from a PC's (see
[Testing a game](../testing.md#scripted-and-recorded-input)).

### Games that play by themselves

Many examples drive themselves at the start, with a `Recording` played in place of
the controller or a script that steers, so that their checks see the same game on every
machine. That is right for a test and wrong for a person who has just opened the game to
play it. One switch, `bevy_ps2::self_play()`, says which it is:

| Where the game runs | `self_play()` | `self_play_asked()` |
|---|---|---|
| The console, every test (`./x pc <game> --test`, `./x web <game> --test`, the console's test runs), the gallery's pictures | true | false |
| The PC's window (`./x pc <game> --run`), the web page, the gallery's player | false | false |
| The same, after F1 or "Play by itself" | true | true |

- Under test and on the console every script runs, and every check and checksum is the
  same from run to run.
- In the window and on the page the game waits for the player: the controller is the
  player's from the first frame, and no script and no checks run.
- **F1** (in the window and on the page), or the **Play by itself** button (on the web
  page and in the gallery's player), starts the game again from its beginning, playing by
  itself exactly as its test does. F1 again starts it again for the player. The window
  does this by starting the program again with `PS2_SELF_PLAY=1` in its environment;
  the page calls the program's `ps2_set_self_play` before starting it.
- The switch does not change while a game runs, so a game may read it at start-up or
  every frame.

A game of your own that drives itself for its test should ask before starting its
script. It is one `if`, as in `players` and `menu` above. A script need not be a
recording either. `examples/hopper` asks the switch in the system that reads the
controller, and writes the same `Intent` from a few lines of steering instead:

From `examples/hopper/src/lib.rs`, lines 221-241:

```rust
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: head for the gem with the lowest `Pickup` number, or the goal when
        // none is left, and jump wherever the floor ahead is not the floor underfoot.
        // ...
        let target = next_gem.map_or(run.goal, |(_, place)| place);
        let way = (target - at.translation).with_y(0.0).normalize_or_zero();
        intent.walk = Vec2::new(way.x, -way.z);
        let ahead = collision.ground(at.translation + way * 0.9 + Vec3::Y * 2.0, 0.0);
        intent.jump = hopper.grounded
            && stats.frame > 20
            && ahead.is_none_or(|floor| (floor - at.translation.y).abs() > 0.05);
        return;
    }
```

Until frame `CHECK_FRAME` the script walks and jumps; after it, or at once where a
person plays, the lines quoted in [The controller](../input.md#the-controller) read the real one.
A script that steers by looking at the world, like this, still works after the level is
changed in Blender; a recording of fixed frames would not.

`self_play_asked()` is true only after F1 or the button. It is for a game that hands
the controller to a player it sees plugged in, as `examples/gleamway` does: in the
window and on the page the keyboard always counts as plugged in, and a player who asked
to watch should still get the show.

From `examples/gleamway/src/demo.rs`, lines 205-218:

```rust
    let asked = bevy_ps2::self_play_asked();
    if !bevy_ps2::self_play() || (!gamepads.is_empty() && !asked) {
        // A player: the real clock from here on.
        demo.decided = true;
        *clock = TimeUpdateStrategy::Automatic;
        println!("a controller is plugged in: the game is yours");
    } else if demo.waited >= ATTRACT {
        demo.decided = true;
        demo.running = true;
        let script = script();
        let why = if asked { "asked" } else { "no controller" };
        println!("{why}: the game plays itself, {} frames", script.frames());
        controllers.play(Port::ONE, script);
    }
```

On a console with a controller plugged in, `gleamway` is the player's; with none it
waits a moment on its title screen and then plays its demo, as an arcade machine does.

### Settings and defaults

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

### Try changing

The first rows are in `examples/players/src/lib.rs`, the last two in other examples.

| Change | What you see | What the checks report |
|---|---|---|
| `.wait(4)` to `.wait(5)` at the top of player 1's script | Everything player 1 does comes one frame later | "player 1 went right on the stick and down on the d-pad", "the rumble reaches player 1's motors and nobody else's", "the stand-in for the controller got the same request" and "what was recorded is what was played" fail: the checks look at fixed frames |
| `controllers.record(Port::ONE, one.frames() as usize);` to `controllers.record(Port::ONE, 5);` | Nothing on screen. The recorder has room for 5 changes and the script makes 10 | "what was recorded is what was played" fails: the recorder stops taking frames after frame 30 |
| `if bevy_ps2::self_play() {` in `setup` to `if true {` | In the PC's window the squares now move by themselves for the first second (60 frames) before the keys work; no checks run there, because `checks` asks the switch too | all 15 checks still pass: under test the switch is true anyway |
| `menu`: delete the line `(20, South),` from `presses` in `examples/menu/src/lib.rs` | With F1, the menu's cursor goes down to OPTIONS and is never confirmed, so the later presses no longer land on the screens they were meant for | "the script passed through every screen in order" and "left and right changed the options" fail; the other 4 of `menu`'s 6 checks pass |
| `hopper`: `&& stats.frame > 20` to `&& false` in `control` of `examples/hopper/src/lib.rs` | With F1, the hopper's script never jumps, and it does not get the gems | "the script jumps" and "the script takes gems, and a taken gem is gone" fail; the other 10 of `hopper`'s 12 checks pass |

### Common mistakes

- **The game plays itself when a person opens it**: the script is started without
  asking `bevy_ps2::self_play()`.
- **The checks fail in the window**: they should not run there at all. Guard them with
  the same switch, as `checks` of `players` does.
- **A recording made yesterday no longer wins the level**: the game changed, not the
  recording. It replays buttons, not what happened.
- **A check passes on the PC and fails on the console**: something moved by seconds
  while the script counts frames. Move per frame, or loosen the check.
- **A recorded analog button reads 1**: pressures are not recorded.
- **`stop_recording` gives `None`**: no recording was running on that port.

### Used in

Every example in which `Recording` or `self_play` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../aim/assist.md#the-aim-example) | `Recording` at `examples/aim/src/lib.rs` line 302; `self_play` at line 281 | A recording presses the buttons while a script sets the view for each test |
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | `self_play` at `examples/aim-targets/src/lib.rs` line 221 | A script sets the view for each test; the checks run only then |
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | `self_play` at `examples/auto-lod/src/lib.rs` line 189 | The camera's ride and the checks run only in self-play |
| [`bricks`](../examples/bricks.md) | `self_play` at `examples/bricks/src/lib.rs` line 242 | A script serves and keeps the bat under the ball |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `self_play` at `examples/bumps/src/lib.rs` line 376 | A script walks a path and jumps where the floor ends |
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | `Recording` at `examples/cameras/src/lib.rs` line 316; `self_play` at line 313 | A script walks; a recording holds the right stick to turn the camera |
| [`climb`](../climbing/climb.md#the-climb-example) | `self_play` at `examples/climb/src/lib.rs` line 280 | A script gives the climbing controls frame by frame |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `Recording` at `examples/debugs/src/script.rs` line 92; `self_play` at `examples/debugs/src/lib.rs` line 185 | A recording holds the button chords that open each debugging tool |
| [`echoes`](../audio/volumes-and-places.md#the-echoes-example) | `self_play` at `examples/echoes/src/lib.rs` line 181 | A script works the volume menu; for a person the music is simply left on |
| [`embers`](../particles/examples.md#the-embers-example) | `self_play` at `examples/embers/src/lib.rs` line 476 | For a person: no checks, and the clock and the controller are theirs at once |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `self_play` at `examples/extras/src/lib.rs` line 357 | The timed script and its checks run only in self-play |
| [`feet`](../ik.md#the-feet-example) | `self_play` at `examples/feet/src/lib.rs` line 258 | A script walks the character over the stairs and the slope |
| [`fog`](../effects/fog.md#the-fog-example) | `self_play` at `examples/fog/src/lib.rs` line 260 | The checks run only in self-play |
| [`forage`](../examples/forage.md) | `self_play` at `examples/forage/src/lib.rs` line 309 | A script walks straight to the nearest drop |
| [`gallery`](../examples/gallery.md) | `self_play` at `examples/gallery/src/lib.rs` line 177 | A script shows the next prop every few frames |
| [`gleamway`](../examples/gleamway.md) | `Recording` at `examples/gleamway/src/demo.rs` line 61; `self_play` at line 206 | A recording plays the whole game; `self_play_asked` decides against a plugged-in player (quoted above) |
| [`grabs`](../climbing.md#the-grabs-example) | `self_play` at `examples/grabs/src/lib.rs` line 288 | A script steps the figure from object to object |
| [`hopper`](../examples/hopper.md) | `self_play` at `examples/hopper/src/lib.rs` line 222 | A script heads for each gem and jumps the gaps (quoted above) |
| [`jukebox`](../audio/music.md#the-jukebox-example) | `self_play` at `examples/jukebox/src/lib.rs` line 183 | A script starts each sound at its frame |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `self_play` at `examples/lantern/src/lib.rs` line 418 | The checks run only in self-play |
| [`layers`](../animation/layers.md#the-layers-example) | `self_play` at `examples/layers/src/lib.rs` line 201 | The buttons are ignored until the checks are done |
| [`ledges`](../climbing.md#the-ledges-example) | `self_play` at `examples/ledges/src/lib.rs` line 288 | A script walks right and presses ✕ whenever there is something to do |
| [`levels`](../levels/example.md#the-levels-example) | `self_play` at `examples/levels/src/lib.rs` line 450 | A script changes level a few times |
| [`lod-props`](../lod/examples.md#the-lod-props-example) | `self_play` at `examples/lod-props/src/lib.rs` line 351 | The camera's ride and the checks run only in self-play |
| [`menu`](../ui.md#the-menu-example) | `Recording` at `examples/menu/src/lib.rs` line 163; `self_play` at line 143 | A recording built from a list of presses walks through every screen (quoted above) |
| [`mist`](../effects/fog.md#the-mist-example) | `self_play` at `examples/mist/src/lib.rs` line 281 | The checks run only in self-play |
| [`motor`](../characters/intent.md#the-motor-example) | `Recording` at `examples/motor/src/lib.rs` line 119; `self_play` at line 389 | A recording walks, crouches, runs and jumps the character |
| [`players`](#the-players-example) | `Recording` at `examples/players/src/lib.rs` line 94; `self_play` at line 161 | Two recordings play both controllers; one is recorded back and compared |
| [`puppet`](../animation/bones.md#the-puppet-example) | `self_play` at `examples/puppet/src/lib.rs` line 144 | A script plays each animation in turn |
| [`screens`](../ui/screens.md#the-screens-example) | `Recording` at `examples/screens/src/lib.rs` line 310; `self_play` at line 279 | A recording works the menus; the clock steps a fixed 20 ms in self-play |
| [`sparks`](../particles/examples.md#the-sparks-example) | `self_play` at `examples/sparks/src/lib.rs` line 125 | A script sways the nozzle and fires one burst |
| [`stress`](../measuring/time-and-memory.md#the-stress-example) | `self_play` at `examples/stress/src/lib.rs` line 127 | A script steps through four loads |
| [`surfaces`](../effects.md#the-surfaces-example) | `self_play` at `examples/surfaces/src/lib.rs` line 358 | The checks run only in self-play |
| [`sweeps`](../collision/sweeps.md#the-sweeps-example) | `self_play` at `examples/sweeps/src/lib.rs` line 291 | A script pushes the ball towards each corner of a path |
| [`targets`](../aim.md#the-targets-example) | `self_play` at `examples/targets/src/lib.rs` line 353 | A script sets the aim at each test's start and leaves the rest to the assist |
| [`tiles`](../examples/tiles.md) | `self_play` at `examples/tiles/src/lib.rs` line 405 | A script walks the chick right and back; the clock steps a fixed 20 ms in self-play |
| [`tweens`](../time/tweens.md#the-tweens-example) | `self_play` at `examples/tweens/src/lib.rs` line 310 | ✕ counts as held until the checks are done |
| [`walker`](../characters.md#the-walker-example) | `Recording` at `examples/walker/src/lib.rs` line 117; `self_play` at line 315 | A recording walks the character and turns its camera |

### What it costs

- Console status: **built for the console, not run on one yet**.
- A recording costs nothing until a game asks for one.
- Recording sets aside 10 bytes per frame of room when it starts, and takes no memory
  after that.
- Button pressures are not recorded: a played-back button reads 1.
- A web page cannot write files, so it cannot save a recording.

## The `players` example

### What it shows

Two players, two controllers: each moves a square of their own. It is the example to read
for a second controller, an action map, rumble, pressure, a dead zone and input played
back from a recording. Each player's hops are counted at the top of the screen.

![The example players on screen](../images/examples/players.png)
*`players` after its recordings have ended: yellow is player 1, blue is player 2, and
each has hopped twice.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc players --run` |
| In a browser | `./x web players --run` |
| On a console | `./x ps2 players --release --run` |
| Its checks | `./x pc players --test`, `./x web players --test`, `./x ps2 players --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or arrow keys | Moves your square, 3 pixels a frame |
| ✕ | Space | Hop: the counter goes up by one and the square is tall while held (△, F, after a swap) |
| ○ | V | Rumble for a tenth of a second |
| START | Enter | Swaps your hop between ✕ and △ |

A second controller is player 2 (in a browser: a second gamepad; the PC's window has
only player 1). In a test and on a console a recording plays both controllers for the
first 60 frames; after that the real controllers are in charge. In the window and on
the page they are in charge from the start; F1 (or "Play by itself" on the page) starts
the game again with the recording.

### Its assets

None. There is no `assets/` folder and no script: two squares and two lines of text,
made in code.

### A tour of the source

One file, `examples/players/src/lib.rs`. Start at the `App`:

From `examples/players/src/lib.rs`, lines 96-105:

```rust
fn main() {
    println!("players");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Log>()
        .add_systems(Startup, setup)
        .add_systems(Update, (watch, play, checks, show).chain())
        .run();
}
```

`Ps2Plugin` brings the controllers, the `Actions` and the `Controllers` resources.
`setup` runs once. The four `Update` systems run every frame in the order written
(`.chain()`): `watch` notes what happened, `play` is the game, `checks` runs once in
frame 60, `show` writes the counters. `Log` is the example's own notebook for the
checks.

**`setup`** binds the actions (quoted under [An action map](#an-action-map)), asks for
pressure and sets player 2's [dead zone](../input.md#a-dead-zone-for-the-sticks), starts the two
recordings where nobody plays (quoted under
[Recorded input for tests](#recorded-input-for-tests)), and spawns a square and a
counter for each player:

From `examples/players/src/lib.rs`, lines 169-184:

```rust
    for player in 0..2 {
        commands.spawn((
            Player(player as u8),
            Quad {
                size: Vec2::splat(SIZE),
                color: COLORS[player],
            },
            Transform::from_translation(START[player].extend(1.0)),
        ));
        commands.spawn((
            Player(player as u8),
            Counter,
            Text::new("", 2, COLORS[player]),
            Transform::from_xyz(-280.0 + 320.0 * player as f32, top - 24.0, 2.0),
        ));
    }
```

`Player(0)` and `Player(1)` are the example's own component: the same number as the
`Port`, which is how `play` knows whose actions move which square. A
[`Quad`](../2d.md#rectangles) is a coloured rectangle and [`Text`](../2d/text.md#text) a line of
text.

**`play`** is the whole game, and every part of it is quoted above: it loops over the
squares, takes `actions.player(Port(player.0))`, moves by `axis(MOVE)`, grows by
`value(HOP)`, counts `just_pressed(HOP)`, sends a rumble for `BUMP` and rebinds for
`SWAP`. Note what is *not* there: no button, no key, no "if player 2". The speed is in
pixels per frame, not per second, so that the checks find the squares at the same
places on a 50 Hz and a 60 Hz machine.

**`watch`** runs first and only writes into `Log`: it counts frames, counts the
connection events per port (quoted under [A second controller](#a-second-controller)),
and at chosen frames notes what the checks will ask about:

From `examples/players/src/lib.rs`, lines 208-227:

```rust
    let motors = [controllers.rumble(Port::ONE), controllers.rumble(Port::TWO)];
    match log.tick {
        35 => {
            log.during = motors;
            // ...
        }
        45 => log.after = motors,
        _ => {}
    }
    for (player, at, quad) in &squares {
        match (player.0, log.tick) {
            (0, 29) => log.grown = quad.size.y,
            (1, 44) => log.rested[0] = at.translation.truncate(),
            (1, 49) => log.rested[1] = at.translation.truncate(),
            _ => {}
        }
    }
```

The frame numbers are those of the comments in `scripts`: the rumble is asked for in
frame 34, so the motors are looked at in 35 and again in 45; ✕ is held in 27 to 29;
player 2's stick is inside its dead zone in 44 to 48.

**The part that plays by itself** is `scripts`, two recordings of 60 frames. Player 1's
is quoted under [Recorded input for tests](#recorded-input-for-tests). Player 2's shows
the rest of what a recording can do:

From `examples/players/src/lib.rs`, lines 122-139:

```rust
    let two = Recording::new()
        .unplugged(6) //                1-6    player 2 plugs in late
        .hold(DPadLeft, 10) //          7-16   30 pixels to the left
        .wait(2) //                    17-18
        .hold(North, 1) //             19      △ is not bound to anything yet
        .wait(1) //                    20
        .hold(South, 1) //             21      a hop
        .wait(3) //                    22-24
        .hold(Start, 1) //             25      swap: from now on △ hops, ✕ does not
        .wait(1) //                    26
        .hold(North, 1) //             27      a hop
        .wait(1) //                    28
        .hold(South, 1) //             29      nothing
        .wait(1) //                    30
        .unplugged(3) //               31-33   pulled out, and put back
        .stick(0.0, 1.0, 10) //        34-43   30 pixels up
        .stick(0.15, 0.0, 5) //        44-48   inside the dead zone: stays put
        .wait(12); //                  49-60
```

**`checks`** returns at once unless it is frame 60 and the game plays by itself:

From `examples/players/src/lib.rs`, lines 300-302:

```rust
    if log.tick != CHECK_TICK || !bevy_ps2::self_play() {
        return;
    }
```

Then it compares `Log` and the world with what the two scripts must have done, and
`t.report()` prints the result. The test runner stops there; the game keeps running,
and the real controllers are back.

**`show`** writes "P1 HOPS 2" and "P2 HOPS 2" only when a number has changed, so the
text is not built again every frame.

### What it checks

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

What they prove, in groups:

- **Two controllers** (the first, and "player 2 plugged in late…"): a recording in each
  port gives two `Gamepad` entities with the right `Port`, and pulling out and plugging
  in arrive as events for the right port.
- **Moving** (the two "went" checks): `axis(MOVE)` follows the stick and the d-pad, for
  each player from their own controller, to the pixel.
- **The dead zone**: a stick at 0.15 inside a dead zone of 0.2 moves nothing, while the
  full stick before it still moved 3 pixels a frame.
- **Actions** ("a held button…", the two about the swap): `just_pressed` is one frame
  per press; `rebind` through `player_mut` changes one player and leaves the other.
- **Pressure**: without a controller that measures it, the value of a pressed button is
  exactly 1.
- **Rumble** (three checks): the request reaches the right port's motors with the
  strength asked for, the PC and web stand-in was told the same (this check is left out
  on the console, where the motors are real), and the motors are off again after the
  100 ms.
- **Recordings** (two checks): what `record` took is byte for byte what `play` fed in,
  and a recording of 60 frames lasts through frame 60.
- **The picture**: player 2's square is really drawn at the place the numbers say.

### Ideas to change

| Change | What happens |
|---|---|
| `const SPEED: f32 = 3.0;` to `6.0` | Both squares go twice as far (first picture below). "player 1 went right on the stick and down on the d-pad", "player 2 went left on the d-pad and up on the stick", "a stick inside the dead zone moves nothing" and "player 2's square is drawn where it stands" fail |
| `Color(60, 200, 255)` in `COLORS` to `Color(255, 80, 80)` | Player 2's square and counter are red (second picture below). All 15 checks still pass: the check of the picture compares with `COLORS` too |
| `const SIZE: f32 = 32.0;` to `64.0` | Both squares are twice the size, and stop sooner at the edges because the limit uses `SIZE`. All 15 checks still pass |
| `let port = Port(player.0);` to `let port = Port::ONE;` | Both squares obey controller 1. Six of the 15 checks fail, as listed under [A second controller](#a-second-controller) |
| `const CHECK_TICK: u32 = 60;` to `50` | Nothing different on screen: the checks run ten frames early, while player 1 has not yet gone down. "player 1 went right on the stick and down on the d-pad" and "what was recorded is what was played" fail |

![Both squares further from their starting places](../images/input/players-speed.png)
*`players` with `SPEED` at 6.0, at the same frame as the example's own picture.*

![The right-hand square and counter in red](../images/input/players-colour.png)
*`players` with player 2's colour changed.*

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 172 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 181 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 99 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 236; `GamepadButton` at line 152; `DeadZone` at line 157 |
| [A second controller](#a-second-controller) | `Port` at `src/lib.rs` line 157 |
| [An action map](#an-action-map) | `Actions` at `src/lib.rs` line 145; `Action` at line 44; `Binding` at line 150 |
| [Rumble](#rumble) | `GamepadRumbleRequest` at `src/lib.rs` line 234; `.rumble` at line 208 |
| [Recorded input and games that play by themselves](#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 94; `self_play` at line 161 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 311 |
- **Engine types:** [`Action`](../reference.md#action),
  [`Actions`](../reference.md#actions), [`Binding`](../reference.md#binding),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`DeadZone`](../reference.md#deadzone),
  [`Display`](../reference.md#display), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`, `ps2-pad`.
- **Assets:** none: everything is made in code.

### Console status

Not run on a console yet. Its one file is `examples/players/src/lib.rs`.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
