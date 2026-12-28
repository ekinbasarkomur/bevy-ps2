# Input

Input is how the player's hands reach the game. On a PlayStation 2 that is the
controller: four face buttons (✕ ○ □ △), a d-pad (the cross of four direction buttons),
two sticks, four shoulder buttons (L1, L2, R1, R2), START and SELECT. A game made with
this engine reads only the controller. On a PC and in a browser the keyboard and the
mouse *are* that controller, with one fixed layout for every game, so a game written
for the console can be played at a desk without a line of extra code.

![Two squares, one yellow and tall at the right, one blue; a hop counter above each](images/input/players-held.png)
*The [`players`](input/more.md#the-players-example) example with ✕ held and the left stick pushed
right on controller 1: the yellow square is twice as tall, and has run to the right.*

In this chapter:

- [The controller](#the-controller): buttons, sticks and the d-pad, as Bevy's
  `Gamepad`; a [table of the buttons](#buttons), a
  [dead zone](#a-dead-zone-for-the-sticks), [pressure](#pressure-sensitive-buttons),
  and the controller [without Bevy](#without-bevy)
  (the [`gamepad`](#the-gamepad-example) example).
- [Keyboard and mouse as the controller](#keyboard-and-mouse-as-the-controller): the
  fixed keys of the PC's window and the web page.
- [A second controller](input/more.md#a-second-controller): whose buttons are these?
- [An action map](input/more.md#an-action-map): the game asks for "jump", not for ✕.
- [Input as a component: ActionState](input/more.md#input-as-a-component-actionstate): the
  actions on the player's own entity, read and written like any component.
- [Rumble](input/more.md#rumble): the two motors.
- [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves):
  a script in place of the player, for tests and demos.
- [The `players` example](input/more.md#the-players-example), which uses all of it.

## The controller

A game wants to know three things about a button (is it held? did it go down just now?
did it come up just now?) and where each stick points. The engine gives the controller
in port 1 (the left socket of the console) to the game as a Bevy `Gamepad`, a component
on an entity. `Ps2Plugin`, the plugin every game of this engine adds, reads the
controllers at the start of every frame, so game code is ordinary Bevy. The controller
in port 2 is a second `Gamepad`.

There is nothing to switch on. This is the smallest real use, the square of
`examples/quads`:

From `examples/quads/src/lib.rs`, lines 122-155:

```rust
fn steer(
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    stats: Res<FrameStats>,
    arena: Res<Arena>,
    mut player: Query<(&mut Transform, &mut Quad), With<Player>>,
) {
    // ...
    let (Some(gamepad), Ok((mut transform, mut quad))) =
        (gamepads.iter().next(), player.single_mut())
    else {
        return;
    };
    let mut direction = gamepad.left_stick();
    if direction.length_squared() < 0.1 {
        direction = Vec2::ZERO; // ignore a stick that does not rest exactly at the centre
    }
    direction.x += gamepad.pressed(GamepadButton::DPadRight) as i32 as f32
        - gamepad.pressed(GamepadButton::DPadLeft) as i32 as f32;
    direction.y += gamepad.pressed(GamepadButton::DPadUp) as i32 as f32
        - gamepad.pressed(GamepadButton::DPadDown) as i32 as f32;
    // Speed in pixels per second: the same on 50 Hz and 60 Hz consoles.
    let step = direction * 240.0 * time.delta_secs();
    // ...
    quad.color = if gamepad.pressed(GamepadButton::South) {
        MARKER
    } else {
        PLAYER
    };
}
```

Line by line:

- `gamepads: Query<&Gamepad>` asks Bevy for every plugged-in controller.
  `gamepads.iter().next()` takes the first one there is. With no controller there is no
  `Gamepad` entity, the `else` branch returns, and nothing moves. The `Gamepad` appears
  when a controller is plugged in and goes when it is pulled out, so always go through
  the query and never keep the entity for later.
- `gamepad.left_stick()` is a `Vec2` (two numbers, x and y). Each runs from −1 to 1,
  with right and up positive. `right_stick()` is the other stick and `dpad()` the d-pad
  as such a pair. `gamepad.get(GamepadAxis::LeftStickX)` gives one axis as an
  `Option<f32>`.
- A stick that has seen use never rests at exactly (0, 0), so the code treats a small
  reading as nothing. (The engine can do this for you: see
  [A dead zone for the sticks](#a-dead-zone-for-the-sticks).)
- `gamepad.pressed(button)` is true for as long as the button is held. Here the four
  d-pad buttons are turned into −1, 0 or 1 and added to the stick, so either moves the
  square.
- `pressed(GamepadButton::South)`: `South` is Bevy's name for ✕, the lowest of the four
  face buttons. While it is held the square has another colour.

The two other questions are `just_pressed(button)`, true only in the frame the button
goes down, and `just_released(button)`, true only in the frame it comes up. A jump wants
`just_pressed`: one press, one jump, however long the thumb stays down. A whole small
game reads its controls like this:

From `examples/bumps/src/lib.rs`, lines 433-441:

```rust
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut walk = gamepad.left_stick();
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad(); // a worn stick never rests exactly at the centre
    }
    intent.walk = walk.clamp_length_max(1.0);
    intent.jump = gamepad.just_pressed(GamepadButton::South);
```

This is `examples/bumps`, a walk through a yard. The stick walks, and the d-pad does when
the stick is at rest; ✕ jumps once per press. Note that the system writes an `Intent` and
moves nothing itself: another system moves the character from the intent. That is what lets
a script write the same `Intent` when nobody plays (see
[Games that play by themselves](input/more.md#games-that-play-by-themselves)).

A game with more than one or two buttons does better with names for them: the engine then
reads the controller itself, and the player's entity carries what was pressed as a
component ([Input as a component: ActionState](input/more.md#input-as-a-component-actionstate)).
`bricks` and `hopper` are written that way and ask for no `Gamepad` at all.

When it runs: the plugin's `read_controller` is in Bevy's `First` schedule, before any
system of the game, so every system of a frame sees the same buttons. (A system of your own
in `First` that needs them goes `.after(Ps2Systems::ReadInput)`:
[`Ps2Systems`](reference.md#ps2systems).)

From `crates/bevy_ps2/src/lib.rs`, lines 410-411:

```rust
            .insert_resource(input::Controllers::open())
            .add_systems(First, input::read_controller)
```

On a console the controller is switched to analog mode and locked there when it is
plugged in, so the sticks work without the player pressing ANALOG.

### Buttons

Bevy names buttons by where they sit, not by what is printed on them. This table gives
every name, and what stands for the button on a PC and in a browser.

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

### A dead zone for the sticks

**A stick needs a dead zone.** A controller that nobody touches does not read (0, 0):
the spring that centres the stick stops a little beside the middle, and a worn one
further out. On the console `examples/cameras` was run on, the right stick at rest read
(0.03, 0.04). That is a twentieth of its travel, and it turned the first-person camera
by 4 degrees a second for as long as the game ran. A walking character creeps in the same
way, and a check such as `stick != Vec2::ZERO` is always true. You do not see it on a PC:
keys and a recording rest at exactly 0. Few sticks reach 1 in every direction either.

So say how much of the stick's travel counts as "not touched". Not with a threshold in
every system: set a dead zone per port, once, for every port whose sticks the game reads.
`Controllers` is a resource the plugin adds; `examples/players` sets a dead zone for
player 2 in its `Startup` system:

From `examples/players/src/lib.rs`, lines 156-157:

```rust
    controllers.enable_pressure();
    controllers.set_dead_zone(Port::TWO, DeadZone::new(0.2, 0.9));
```

Up to the first number (the stick's distance from its centre) `left_stick()` and
`right_stick()` read (0, 0); from there the reading grows evenly and has length 1 at
the second. It is measured on the stick as a whole, so directions are not bent towards
the axes. The start is `DeadZone::NONE`: sticks are reported as the controller sends
them, which is what the examples that do their own thresholding expect. A dead zone
stays when the controller is pulled out and put back.

Bevy has a filter of its own, `GamepadSettings`, and the plugin does not use it. The
plugin does not add Bevy's `InputPlugin`: it writes each controller's buttons and sticks
straight into its `Gamepad`, as they come (with the dead zone above taken out), and any
button with a value above 0 counts as pressed. A `GamepadSettings` component on the
entity (Bevy adds a default one with the `Gamepad`) changes nothing, and Bevy's other
gamepad messages (`GamepadEvent`, `GamepadButtonChangedEvent` and the like) are not
sent: `GamepadConnectionEvent` and `GamepadRumbleRequest` are the two there are.

### Pressure-sensitive buttons

A DualShock 2 (the PlayStation 2's own controller) measures how hard the d-pad, the four
face buttons and L1, R1, L2 and R2 are pressed. Ask for it once with
`controllers.enable_pressure()`, the first of the two lines quoted above. From a few
frames later `Gamepad::get(button)` is 0 for a button that is up and runs from just
above 0 (touched) to 1 (pressed hard) for one that is down. `examples/players` reads it
through its [action map](input/more.md#an-action-map), where the value of a button is its pressure,
and makes the square taller the harder ✕ is pressed:

From `examples/players/src/lib.rs`, lines 246-247:

```rust
        // 1 for a pressed button, or how hard it is pressed where the controller says.
        quad.size.y = SIZE * (1.0 + me.value(HOP));
```

- `pressed`, `just_pressed` and `just_released` do not change: they follow the
  controller's own word on whether the button is down.
- Without `enable_pressure`, for SELECT, START, L3 and R3, for other controllers, on
  the web and on a PC, a button that is down reads 1. Write the game so that 1 is a
  sensible value: in `players` the square is then simply twice as tall, as in the
  picture at the top of this chapter.
- With pressure on, `Gamepad::dpad()` is no longer made of whole numbers: it is built
  from the four d-pad values. Use `pressed(GamepadButton::DPadUp)` where a yes or no is
  wanted.
- Recordings do not hold pressures: a played-back button reads 1.

### Without Bevy

The crate under all of this, `ps2-pad`, works on its own. A program without Bevy loads
the drivers, opens a port and reads it in its own loop, as
[the `gamepad` example](#the-gamepad-example) does:

From `examples/gamepad/src/lib.rs`, lines 18-22:

```rust
    let init = ps2_pad::init();
    t.check("drivers load", init.is_ok());
    let pad = Pad::open(0);
    t.check("port 0 opens", pad.is_ok());
    let Ok(pad) = pad else { t.finish() };
```

`pad.read()` then gives `Some(input)` while a controller is there: `input.buttons` with
`pressed(Buttons::CROSS)`, and `input.left` and `input.right`, each a pair of numbers
from −128 to 127 with right and *down* positive, as the console counts them.
`Pad::open(1)` is port 2. `pad.set_rumble(small, large)` sets the two motors (on or
off, and 0 to 255) until told otherwise; `ps2_pad::stop_rumble()` stops them all.
`pad.enable_pressure()` and `pad.read_all()` give the pressure on each button, in the
order of `ps2_pad::PRESSURE_ORDER`.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `pressed`, `just_pressed`, `just_released` | | Held; went down this frame; came up this frame |
| `left_stick()`, `right_stick()`, `dpad()` | | A `Vec2`, each axis −1 to 1, up and right positive |
| `controllers.set_dead_zone(port, zone)` | `DeadZone::NONE` | How much of a stick's travel reads as (0, 0) and as all the way |
| `DeadZone::new(inner, outer)` | | For example `DeadZone::new(0.2, 0.95)`; `inner` is kept between 0 and 0.99, `outer` between `inner` + 0.01 and 1 |
| `controllers.enable_pressure()` | off | `Gamepad::get(button)` then runs from just above 0 to 1 on a DualShock 2; otherwise a button that is down reads 1 |

### Try changing

The first rows are in `examples/quads/src/lib.rs` (run it with `./x pc quads --run`),
the others in `examples/players/src/lib.rs` (`./x pc players --run`; press F1 there to
watch the recording, which is what its checks see).

| Change | What you see | What the checks report |
|---|---|---|
| `quads`: `direction * 240.0` to `direction * 480.0` | The square on the controller moves twice as fast | all 7 checks still pass: they run in frame 150, and `steer` does nothing until then |
| `quads`: `gamepad.pressed(GamepadButton::South)` to `gamepad.just_pressed(...)` | The square changes colour for one frame only, a flicker, instead of for as long as ✕ (Space) is held | all 7 checks still pass, for the same reason |
| `players`: `DeadZone::new(0.2, 0.9)` to `DeadZone::new(0.1, 0.9)` | Player 2's square creeps a pixel to the right in frames 44 to 48, where the recording holds the stick at 0.15 | "a stick inside the dead zone moves nothing" and "player 2 went left on the d-pad and up on the stick" fail |
| `players`: `set_dead_zone(Port::TWO, ...` to `Port::ONE` | The same creep, two pixels now: player 2 has no dead zone at all | the same two checks fail |
| `players`: delete the line `controllers.enable_pressure();` | Nothing on a PC or the web: there a pressed button reads 1 anyway (`Pad::enable_pressure` of `crates/ps2-pad/src/host.rs` does nothing) | all 15 checks still pass |
| `players`: `.hold(South, 3)` to `.hold(South, 1).wait(2)` in `scripts` | Player 1's square is tall for one frame instead of three | "a pressed button without pressure reads 1" fails: `watch` measures the square at the start of frame 29, as frame 28 left it. (With `.hold(South, 2).wait(1)` all 15 still pass, for that reason) |

### Common mistakes

- **Nothing reacts in `./x pc <game> --test`**: there is no controller in a test. See
  [the three platforms](#the-three-platforms).
- **A jump repeats while the button is held**: the code asks `pressed`; ask
  `just_pressed`.
- **The character drifts with nobody touching the stick**: a worn stick. Set a
  [dead zone](#a-dead-zone-for-the-sticks), or compare the stick's length with a
  threshold as `quads` and `bumps` do.
- **The stick's y is upside down**: `left_stick()` is positive *up*, as Bevy has it. The
  raw `ps2-pad` reading (`input.left`) is positive *down*.
- **`GamepadSettings` or a `GamepadButtonChangedEvent` reader does nothing**: the plugin
  does not run Bevy's `InputPlugin`. Use `Controllers` and the `Gamepad` itself.
- **A kept `Entity` of a gamepad stops answering**: the `Gamepad` component leaves the
  entity while the controller is out. Query every frame.

### Used in

Every example in which `Gamepad`, `GamepadButton` or `DeadZone` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `GamepadButton` at `examples/actors/src/lib.rs` line 212 | Only in the bindings: ✕ jumps, R2 runs, ○ crouches. No system reads a `Gamepad` |
| [`aim`](aim/assist.md#the-aim-example) | `Gamepad` at `examples/aim/src/lib.rs` line 295; `GamepadButton` at line 116 | The right stick turns the view; ✕ switches the aim assist, □ its way of choosing |
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `Gamepad` at `examples/aim-targets/src/lib.rs` line 259 | The right stick turns the view |
| [`beep`](audio.md#the-beep-example) | `Gamepad` at `examples/beep/src/lib.rs` line 87; `GamepadButton` at line 101 | The face buttons play notes, the d-pad a thud; the left stick bends a hum |
| [`blast`](blast/example.md#the-blast-example) | `Gamepad` at `examples/blast/src/lib.rs` line 392; `GamepadButton` at line 405 | ✕ a bomb, □ the blades, ○ the rockets, △ a shot, R1 everything whole again; not read while the script plays |
| [`bot`](ecs/the-bot.md#the-bot-example) | `Gamepad` at `examples/bot/src/lib.rs` line 224; `GamepadButton` at line 337 | The stick or the d-pad moves the player's square; START begins again when it was caught |
| [`bricks`](examples/bricks.md) | `GamepadButton` at `examples/bricks/src/lib.rs` line 181 | Stick or d-pad moves the bat; ✕ serves, START starts again: only in the bindings |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Gamepad` at `examples/bumps/src/lib.rs` line 404; `GamepadButton` at line 441 | Stick or d-pad walks, ✕ jumps (quoted above) |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Gamepad` at `examples/cameras/src/lib.rs` line 321; `GamepadButton` at line 339; `DeadZone` at line 200 | The left stick walks; △ is the next camera, ✕ a shake |
| [`city`](city.md#the-city-example) | `Gamepad` at `examples/city/src/lib.rs` line 294; `GamepadButton` at line 302 | The d-pad changes the settings while you look: right and left the draw distance, up the size of the ground's pieces, down the fog |
| [`climb`](climbing/climb.md#the-climb-example) | `Gamepad` at `examples/climb/src/lib.rs` line 278; `GamepadButton` at line 332 | Stick or d-pad walks and moves along a ledge; ✕ grabs and pulls up, □ lets go |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `GamepadButton` at `examples/debugs/src/script.rs` line 88 | Names the buttons its recording holds to open the debugging tools |
| [`doors`](levels/flow.md#the-doors-example) | `Gamepad` at `examples/doors/src/lib.rs` line 342 | The stick or the d-pad walks the player, in the game's own system |
| [`echoes`](audio/volumes-and-places.md#the-echoes-example) | `Gamepad` at `examples/echoes/src/lib.rs` line 178; `GamepadButton` at line 220 | The d-pad picks and changes a volume; ✕ the other tune, □ the hum |
| [`embers`](particles/examples.md#the-embers-example) | `Gamepad` at `examples/embers/src/lib.rs` line 377; `GamepadButton` at line 404 | Stick or d-pad and ✕ work the emitters |
| [`feet`](ik.md#the-feet-example) | `Gamepad` at `examples/feet/src/lib.rs` line 247; `GamepadButton` at line 272 | The left stick walks; ✕ marches on the spot, △ switches the foot placing |
| [`fields`](tiles/examples.md#the-fields-example) | `Gamepad` at `examples/fields/src/lib.rs` line 178 | The left stick runs, after the script |
| [`forage`](examples/forage.md) | `Gamepad` at `examples/forage/src/lib.rs` line 303; `GamepadButton` at line 328 | Stick or d-pad walks; START starts again |
| [`gallery`](examples/gallery.md) | `Gamepad` at `examples/gallery/src/lib.rs` line 170; `GamepadButton` at line 184 | D-pad or L1/R1 changes the prop; ✕ stops the stand, the stick turns it |
| [`gleamway`](examples/gleamway.md) | `Gamepad` at `examples/gleamway/src/demo.rs` line 198; `GamepadButton` at line 76 | Asks whether a controller is plugged in at all; buttons are read through actions |
| [`grabs`](climbing.md#the-grabs-example) | `Gamepad` at `examples/grabs/src/lib.rs` line 281; `GamepadButton` at line 294 | Stick or d-pad steps the figure to the next object |
| [`guards`](sight/guards.md#the-guards-example) | `Gamepad` at `examples/guards/src/lib.rs` line 764; `GamepadButton` at line 277 | Its `control` copies the stick and R2 into the player's `MoveIntent` |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `Gamepad` at `examples/hitboxes/src/lib.rs` line 279; `GamepadButton` at line 286 | □ slashes, ✕ swings the flail; not read while the script plays |
| [`hopper`](examples/hopper.md) | `GamepadButton` at `examples/hopper/src/lib.rs` line 192 | Stick or d-pad walks, ✕ jumps, START starts again, all through bindings: no system reads a `Gamepad` |
| [`jukebox`](audio/music.md#the-jukebox-example) | `Gamepad` at `examples/jukebox/src/lib.rs` line 181; `GamepadButton` at line 201 | Face buttons start sounds; R1 held is a siren bent by the stick; d-pad is the volume |
| [`launches`](assets/files.md#the-launches-example) | `Gamepad` at `examples/launches/src/lib.rs` line 184; `GamepadButton` at line 196 | ✕ counts a press and saves; △ starts the count again |
| [`layers`](animation/layers.md#the-layers-example) | `Gamepad` at `examples/layers/src/lib.rs` line 217; `GamepadButton` at line 228 | ✕ and □ ease animation layers out and in |
| [`ledges`](climbing.md#the-ledges-example) | `Gamepad` at `examples/ledges/src/lib.rs` line 286; `GamepadButton` at line 308 | Stick or d-pad walks; ✕ vaults, grabs, pulls up; □ or ○ lets go |
| [`levels`](levels/example.md#the-levels-example) | `Gamepad` at `examples/levels/src/lib.rs` line 433; `GamepadButton` at line 462 | ✕ goes to the other level |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Gamepad` at `examples/lifecycle/src/lib.rs` line 465; `GamepadButton` at line 465 | One helper, `pressed`, asks every controller; START begins and pauses the game |
| [`lod`](lod/examples.md#the-lod-example) | `Gamepad` at `examples/lod/src/lib.rs` line 157 | The left stick runs, after the script |
| [`menu`](ui.md#the-menu-example) | `Gamepad` at `examples/menu/src/lib.rs` line 349; `GamepadButton` at line 358 | START pauses the game; the menus read the controller themselves |
| [`motor`](characters/intent.md#the-motor-example) | `Gamepad` at `examples/motor/src/lib.rs` line 436; `GamepadButton` at line 449 | Stick or d-pad walks, R1 runs, ✕ jumps, ○ crouches |
| [`moves`](characters/moves.md#the-moves-example) | `Gamepad` at `examples/moves/src/lib.rs` line 521; `GamepadButton` at line 545 | The stick and ✕ go into the `MoveIntent`; ○, □ and △ start the moves that are not a walk |
| [`music`](audio/music.md#the-music-example) | `Gamepad` at `examples/music/src/lib.rs` line 60; `GamepadButton` at line 63 | ✕ plays a sound effect over the music |
| [`occluders`](occluders.md#the-occluders-example) | `Gamepad` at `examples/occluders/src/lib.rs` line 526; `GamepadButton` at line 537 | Moves the camera; ✕ switches occlusion off and on, △ lifts the camera, □ draws the boxes' lines |
| [`platformer`](2d/bodies.md#the-platformer-example) | `Gamepad` at `examples/platformer/src/lib.rs` line 487; `GamepadButton` at line 500 | Its `control` copies the stick and ✕ into the hero's `Move2d`: down with ✕ is a drop through a plank |
| [`players`](input/more.md#the-players-example) | `Gamepad` at `examples/players/src/lib.rs` line 236; `GamepadButton` at line 152; `DeadZone` at line 157 | Two gamepads found by their port; a dead zone on player 2's sticks; pressure asked for |
| [`playground`](blender/playground.md#the-playground-example) | `GamepadButton` at `examples/playground/src/lib.rs` line 182 | Four buttons bound to actions; the hero reads them because of his property `Player` |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Gamepad` at `examples/projectiles/src/lib.rs` line 288; `GamepadButton` at line 296 | ✕ fires every lane; not read while the script plays |
| [`puppet`](animation/bones.md#the-puppet-example) | `Gamepad` at `examples/puppet/src/lib.rs` line 135; `GamepadButton` at line 154 | The d-pad picks an animation and its speed; ✕ pauses; the stick turns the fish |
| [`quads`](first-programs.md#the-quads-example) | `Gamepad` at `examples/quads/src/lib.rs` line 123; `GamepadButton` at line 141 | Stick or d-pad moves a square, ✕ colours it (quoted above) |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `Gamepad` at `examples/ragdoll/src/lib.rs` line 458; `GamepadButton` at line 492 | △ limp or up again, R2 takes hold, the right stick aims |
| [`rally`](examples/rally.md) | `Gamepad` at `examples/rally/src/lib.rs` line 267; `GamepadButton` at line 275 | The stick or d-pad steers; ✕ is the throttle, □ or ○ the brake; START a new race |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Gamepad` at `examples/reactions/src/lib.rs` line 509; `GamepadButton` at line 518 | □ swings the arms, ✕ fires; not read while the script plays |
| [`rope`](rope.md#the-rope-example) | `Gamepad` at `examples/rope/src/lib.rs` line 334; `GamepadButton` at line 368 | The stick runs the trolley; ✕ and ○ act on the ropes |
| [`scene`](examples/scene.md) | `Gamepad` at `examples/scene/src/lib.rs` line 175; `GamepadButton` at line 196 | Reads the left stick axis by axis with `get(GamepadAxis::…)`, and the d-pad |
| [`screens`](ui/screens.md#the-screens-example) | `Gamepad` at `examples/screens/src/lib.rs` line 770; `GamepadButton` at line 310 | START pauses, ✕ opens a text box; the menus read the rest |
| [`sparks`](particles/examples.md#the-sparks-example) | `Gamepad` at `examples/sparks/src/lib.rs` line 122; `GamepadButton` at line 140 | Stick or d-pad moves the nozzle; ✕ is a burst; d-pad up and down change the count |
| [`sprites`](2d/pictures.md#the-sprites-example) | `Gamepad` at `examples/sprites/src/lib.rs` line 163 | Stick or d-pad moves a sprite |
| [`states`](animation/states.md#the-states-example) | `Gamepad` at `examples/states/src/lib.rs` line 476; `GamepadButton` at line 489 | The stick and □ choose idle, walk or run, ✕ a jump, R2 the aim |
| [`streaming`](tiles/examples.md#the-streaming-example) | `Gamepad` at `examples/streaming/src/lib.rs` line 145 | The left stick runs, after the script |
| [`stress`](measuring/time-and-memory.md#the-stress-example) | `Gamepad` at `examples/stress/src/lib.rs` line 126; `GamepadButton` at line 159 | D-pad up and down change the load; ✕ and △ change what is drawn |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `Gamepad` at `examples/sweeps/src/lib.rs` line 283 | Stick or d-pad pushes the ball |
| [`targets`](aim.md#the-targets-example) | `Gamepad` at `examples/targets/src/lib.rs` line 348; `GamepadButton` at line 392 | The right stick aims; L2 held aims closer; R2 fires or swings |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Gamepad` at `examples/thicket/src/lib.rs` line 183; `GamepadButton` at line 198 | `control` copies the left stick or the d-pad into the walk, and Square and Circle into `Wish`; while the script plays, it writes the same two |
| [`tiles`](examples/tiles.md) | `Gamepad` at `examples/tiles/src/lib.rs` line 582; `GamepadButton` at line 603 | Stick or d-pad walks the chick, ✕ jumps |
| [`tweens`](time/tweens.md#the-tweens-example) | `Gamepad` at `examples/tweens/src/lib.rs` line 309; `GamepadButton` at line 313 | ✕ held fires, behind a cooldown |
| [`walker`](characters.md#the-walker-example) | `Gamepad` at `examples/walker/src/lib.rs` line 347; `GamepadButton` at line 357 | Stick or d-pad walks, R1 runs, ✕ jumps, ○ crouches, L2 aims |

### What it costs

- Console status: reading one controller's buttons and sticks is **run on a real PlayStation
  2**. The checks of the dead zone and of button pressures passed there too (`players`),
  played by a recording: nobody has tried them with a hand on the pad.
- The controllers are read once a frame for the two ports, before the game's systems
  run. Only what changed since the last frame is written to the `Gamepad` component, so
  a controller nobody touches costs a comparison. Its time is inside every frame time
  this book quotes (for example the 2.8 ms of `examples/quads`, see
  [Performance](performance.md#what-things-cost)).
- Pressures and the dead zone cost nothing until a game asks for them.
- No multitap (more than two controllers), and no controllers other than the standard
  pad: see [Not there yet](#not-there-yet).

## The `gamepad` example

### What it shows

The controller without Bevy: a square moved with the d-pad or the left stick, in a
colour chosen with the face buttons. It is 81 lines, and it is the program to read to
see what lies under a `Gamepad`. Its checks work with or without a controller plugged
in.

You see a white square, 48 pixels wide, in the middle of a dark blue screen. There is
no picture of it in this book: the tool that takes the examples' pictures steps a
program one frame at a time, and this program has no Bevy `App` to step. It runs in one
loop of its own, which is what it is here to show.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gamepad --run` |
| In a browser | `./x web gamepad --run` |
| On a console | `./x ps2 gamepad --release --run` |
| Its checks | `./x pc gamepad --test`, `./x web gamepad --test`, `./x ps2 gamepad --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| D-pad | arrow keys | Moves the square, 4 pixels a frame |
| Left stick | W A S D | Moves the square, up to 5 pixels a frame |
| ✕ | Space | Blue |
| ○ | V | Red |
| △ | F | Green |
| □ | C | Pink |

Nothing plays by itself: the checks are over before the loop starts, and then the
square waits for you. It never asks `self_play`, so F1 makes no difference to what it
does. The keys are the fixed ones of [Keyboard and mouse](#keyboard-and-mouse).

### Its assets

None. There is no `assets/` folder and no script: the square and the background are
drawn in code.

### A tour of the source

There is no `App` here. `main` is a plain function that runs from top to bottom and
ends in a loop. On a PC a second, tiny `main` comes first, because no `Ps2Plugin` is
there to set up the stand-in for the TV:

From `examples/gamepad/src/main.rs`, lines 2-8:

```rust
fn main() {
    // There is no Ps2Plugin here to do it: the PC's stand-in for the TV, which paces the
    // frames and, in a window (`./x pc gamepad --run`), shows them and reads the keyboard
    // and the mouse.
    bevy_ps2::desktop::install();
    gamepad::ps2_main();
}
```

That one call is also what makes the keyboard the controller in the window.

**Opening the port.** The program loads the controller drivers, opens port 0 (the
console counts from 0: this is port 1, the left socket) and checks both steps. That code
is quoted under [Without Bevy](#without-bevy). If the port did not open there is nothing
to show, and `t.finish()` ends the program with the checks so far.

**Waiting for the controller.** A console's driver needs a moment to notice a
controller, so the program gives it a second before it decides that none is there:

From `examples/gamepad/src/lib.rs`, lines 24-42:

```rust
    // The driver needs a moment to detect the controller: allow about one second.
    for _ in 0..60 {
        if pad.connected() {
            break;
        }
        screen.wait_vsync();
    }
    // ...
    t.check("driver reports no fault", !pad.failed());
    if pad.connected() {
        let input = pad.read();
        println!("first reading: {input:?}");
        t.check("a connected controller can be read", input.is_some());
    }
    t.report(); // the test runner stops here; the demo keeps running on the console
```

`screen.wait_vsync()` waits for the TV to finish a picture: one frame. The fourth check
runs only if a controller is there, which is why the count of checks differs between a
test on a PC (three) and a console with a controller (four). (`Ps2Plugin` does this
waiting for a Bevy game: its `Gamepad` simply appears a few frames in.)

**The loop.** Every frame: read, move, colour, draw.

From `examples/gamepad/src/lib.rs`, lines 48-80:

```rust
    loop {
        if let Some(input) = pad.read() {
            let b = input.buttons;
            // Stick: ignore small values around the centre (worn sticks never rest at exactly 0).
            let stick = |v: i8| {
                if v.unsigned_abs() > 40 {
                    v as i32 / 24
                } else {
                    0
                }
            };
            x += stick(input.left.0)
                + 4 * (b.pressed(Buttons::RIGHT) as i32 - b.pressed(Buttons::LEFT) as i32);
            y += stick(input.left.1)
                + 4 * (b.pressed(Buttons::DOWN) as i32 - b.pressed(Buttons::UP) as i32);
            x = x.clamp(0, w - SIZE);
            y = y.clamp(0, h - SIZE);
            for (button, c) in [
                (Buttons::CROSS, Rgb(90, 140, 255)),
                (Buttons::CIRCLE, Rgb(255, 70, 70)),
                (Buttons::TRIANGLE, Rgb(60, 220, 120)),
                (Buttons::SQUARE, Rgb(255, 120, 200)),
            ] {
                if b.pressed(button) {
                    color = c;
                }
            }
        }
        screen.wait_vsync();
        screen.clear(&mut p, BACKGROUND);
        screen.rect(&mut p, x, y, x + SIZE, y + SIZE, color);
        p.send_and_finish();
    }
```

- `pad.read()` is `None` while no controller is there, and the square stays put.
- `input.left` is the stick as the console sends it: −128 to 127, right and down
  positive. The small closure `stick` is this program's own dead zone: up to 40 it
  reads 0, beyond that it is divided by 24, so full tilt (127) is 5 pixels a frame.
  Screen coordinates also grow downwards, so nothing has to be turned over here; the
  engine's `Gamepad` turns y over to match Bevy.
- `b.pressed(Buttons::RIGHT)` is the d-pad. There is no `just_pressed` at this level:
  a program that wants it keeps last frame's buttons and compares, which is what the
  plugin does for a `Gamepad`.
- A face button sets the colour, and the colour stays when the button is let go.

Everything in this chapter after "Without Bevy" (ports as components, actions, rumble
requests, recordings) is built in `crates/bevy_ps2/src/input.rs` on these same calls.

### What it checks

3 checks in a run on a PC (`./x pc gamepad --test`); the program prints each with `ok` or
`FAIL`:

- drivers load
- port 0 opens
- driver reports no fault

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

The first two prove that the controller drivers load and that a port can be
opened. The
third proves the driver did not give up on the port. The fourth, "a connected controller
can be read", runs only where a controller is plugged in: it proves that a controller
that reports itself ready also hands over a reading. None of them needs a person, so
they pass in a test, where no controller is ever connected.

### Ideas to change

| Change | What happens |
|---|---|
| `const SIZE: i32 = 48;` to `96` | The square is twice as wide and high, and still stops at the screen's edges, because the clamps use `SIZE`. All 3 checks still pass |
| `v.unsigned_abs() > 40` to `> 0` | On a worn controller the square drifts by itself: every small reading now counts (the closure `stick` in `main`). With the keyboard you see no difference: W A S D give 0 or 127 |
| `v as i32 / 24` to `v as i32 / 12` | The stick (W A S D) moves the square twice as fast, 10 pixels a frame; the d-pad (arrow keys) is still 4 |
| `Rgb(90, 140, 255)` in the `Buttons::CROSS` row to `Rgb(255, 255, 0)` | ✕ (Space) makes the square yellow instead of blue |
| `Pad::open(0)` to `Pad::open(1)` | The program reads port 2. In the PC's window nothing moves the square: the keyboard is port 1. All 3 checks still pass: the port opens, with no controller in it |

### Uses

| Feature or property | Where in this example |
|---|---|
| [A window on the PC build](PLATFORMS.md#a-window-on-the-pc-build) | `desktop::install` at `src/main.rs` line 6 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 16 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`, `ps2-pad`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2. Its one file is `examples/gamepad/src/lib.rs` (and the
PC's entry point, `src/main.rs`). [The examples' gallery](gallery.md) runs it in a web
page, with its code beside it.

## Keyboard and mouse as the controller

A console game should also be playable where it is developed: on a PC, and on a web
page anybody can open. So that no game needs a second set of controls, the engine turns
the keyboard and the mouse into the controller in port 1 before the game sees anything.
Games read only the controller; pressing Space is exactly pressing ✕.

There is nothing to do in the game. Run it in the PC's window or on the web page, and
click the picture to hand it the mouse:

```sh
./x pc <game> --run       # a window: keyboard, mouse and sound
./x web <game> --run      # a page in the browser
```

Every example that reads the controller is played this way on a PC, and each example's
"Controls" in this book gives the keys beside the buttons.

### Keyboard and mouse

The layout is fixed and the same for every game. It is two tables in the engine:

From `crates/bevy_ps2/src/desktop/keys.rs`, lines 22-49:

```rust
/// Every key and mouse button that presses a button of the controller.
pub const KEYS: [(&str, Buttons); 16] = [
    ("ArrowUp", Buttons::UP),
    ("ArrowDown", Buttons::DOWN),
    ("ArrowLeft", Buttons::LEFT),
    ("ArrowRight", Buttons::RIGHT),
    ("Space", Buttons::CROSS),
    ("KeyC", Buttons::SQUARE),
    ("KeyV", Buttons::CIRCLE),
    ("KeyF", Buttons::TRIANGLE),
    ("MouseLeft", Buttons::R2),
    ("MouseRight", Buttons::L2),
    ("KeyQ", Buttons::L1),
    ("KeyE", Buttons::R1),
    ("ShiftLeft", Buttons::L3),
    ("MouseMiddle", Buttons::R3),
    ("Enter", Buttons::START),
    ("Tab", Buttons::SELECT),
];

/// The keys that push the left stick, and which way: (x, y), with right and down
/// positive as the console counts them.
pub const STICK_KEYS: [(&str, (i8, i8)); 4] = [
    ("KeyW", (0, -1)),
    ("KeyA", (-1, 0)),
    ("KeyS", (0, 1)),
    ("KeyD", (1, 0)),
];
```

The names at the left are the browser's names for keys (`KeyboardEvent.code`). They say
where a key is on the keyboard, not what is printed on it, so W A S D is that block of
keys on any layout. The same in a table for people:

| Controller | Keyboard and mouse |
|---|---|
| Left stick | W A S D, at full tilt |
| Right stick | Mouse movement; it springs back to the centre when the mouse stops |
| D-pad | Arrow keys |
| △, □, ○, ✕ | F, C, V, Space: laid out like the controller's diamond, △ on top, □ on the left, ○ on the right, ✕ below |
| L1, R1 | Q, E |
| L2, R2 | Right mouse button, left mouse button |
| L3, R3 | Left Shift, middle mouse button |
| SELECT, START | Tab, Enter |
| (not a button) | Escape gives the mouse back; F1 starts the game again playing by itself |

- **W A S D are the left stick**, at full tilt: one key pushes that axis all the way,
  two together are the stick's corner, with both axes all the way. Both keys of one
  axis together (A and D) leave that axis at rest.
- **The mouse is the right stick.** Every frame, for each axis, the stick becomes its
  last value times 0.5 plus the pixels the mouse moved this frame divided by 32, kept
  between −1 and 1. So the stick springs back to the centre when the mouse stops (half
  of it is left each frame: from full tilt to the centre in about 7 frames), and a
  steady 16 pixels a frame (800 pixels a second at 50 frames a second) is full tilt.
  Moving the mouse up is the stick up (positive y in `right_stick()`), as on a pad. No
  dead zone is added; the game's [dead zone](#a-dead-zone-for-the-sticks) applies as for
  a pad. This is the whole rule:

From `crates/bevy_ps2/src/desktop/keys.rs`, lines 105-108:

```rust
pub fn aim(stick: (f32, f32), moved: (f32, f32)) -> (f32, f32) {
    let axis = |at: f32, by: f32| (at * MOUSE_SPRING + by * MOUSE_SENSITIVITY).clamp(-1.0, 1.0);
    (axis(stick.0, moved.0), axis(stick.1, moved.1))
}
```

- The tables and these numbers live in `crates/bevy_ps2/src/desktop/keys.rs` and
  `web/player.js`; a test keeps the two equal, so the window and the page behave alike.
  `node tools/page-keys.mjs <game>` (after `./x web <game>`) runs the page's part under
  Node with a stand-in for the browser: it presses keys and mouse buttons, moves the
  mouse, and checks what the game is sent and what the page keeps from the browser.
- A game cannot read a key as a key: only the controller it imitates.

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
[Games that play by themselves](input/more.md#games-that-play-by-themselves)).

### The three platforms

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
be a [recording](input/more.md#recorded-input-for-tests) played in place of the controller. Such a
script runs only where nobody plays: see
[Games that play by themselves](input/more.md#games-that-play-by-themselves).

### Try changing

There is no game code to change here, so the first rows are things to do in a window,
and the last three are the engine's two numbers and one of its keys. The checks of the
layout are the tests at the bottom of `crates/bevy_ps2/src/desktop/keys.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| In `./x pc quads --run`, hold W and D together | The square goes up and to the right, 1.4 times as fast as straight: the stick is in its corner, (1, 1), and `steer` of `quads` uses it as it comes (`left_stick` in `keys.rs`) | No checks run in a window |
| The same in `./x pc players --run` | The square is no faster on the diagonal: `Binding::read` in `crates/bevy_ps2/src/actions.rs` shortens a stick to length 1 | No checks run in a window |
| Hold A and D together | The square stops: both keys of an axis leave it at rest (`left_stick` in `keys.rs`) | The test `w_a_s_d_are_the_left_stick` holds exactly this |
| Run `./x pc players --test` instead of `--run` | No window, and no keyboard: both controllers are recordings | all 15 checks pass |
| `MOUSE_SENSITIVITY` from `1.0 / 32.0` to `1.0 / 16.0` | The mouse turns the right stick twice as far: 8 pixels a frame is full tilt (`aim` in `keys.rs`) | The tests `the_mouse_is_the_right_stick` (4 pixels a frame no longer settles at a quarter) and `the_web_page_has_the_same_stick_and_mouse` fail |
| `MOUSE_SPRING` from `0.5` to `0.9` | The stick comes back slowly after the mouse stops, and 3.2 pixels a frame is already full tilt | The same two tests fail |
| `("Space", Buttons::CROSS)` to `("KeyX", Buttons::CROSS)` | In the window X is ✕ and Space does nothing; the web page still has Space | The tests `each_key_is_its_button` and `the_web_page_has_the_same_keys` fail: the window and the page must agree |

### Common mistakes

- **The mouse does nothing**: the game does not have it yet. Click the picture (the
  page) or the window.
- **A mouse button did nothing on the first click, on the page**: that click took the
  mouse. Mouse buttons count from the next one.
- **The view stops turning at the edge of the screen, in the PC's window**: the window
  cannot hold the pointer. Move the mouse back towards the middle.
- **The keys do nothing in the gallery**: the game has the keyboard only while its
  picture has the orange frame. Click it.
- **The game ignores the keyboard for its first seconds**: you pressed F1 (or the
  program was started with `PS2_SELF_PLAY=1`), and its script is playing. F1 again.
- **Wanting a key the layout does not have** (a number key, say): a game cannot read
  one. Put the function on a controller button.

### Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

That is the point of it: no example names a key, and every example is played with
these keys in the PC's window and on the web page. What a program can name is the
window itself. [`gamepad`](#the-gamepad-example), which has no `Ps2Plugin`, installs it
by hand in its `src/main.rs` (quoted in its tour); in a Bevy game the plugin does. The
keys each example uses are in its "Controls" section, and in the comment at the top of
its `src/lib.rs`.

### What it costs

- Console status: not for the console. This is the PC build's window and the web page.
- The keyboard and mouse are always port 1 and count as a controller that is plugged in.
- In a browser a real gamepad is port 1 too, together with the keyboard and mouse.
- In a test or a plain PC build there is no controller at all.

## Not there yet

The multitap (more than two controllers), and controllers other than the standard pad
(steering wheels, light guns, a mouse or keyboard read as such: they only imitate the
controller). A gamepad in the PC build's window is on the [roadmap](ROADMAP.md).

## Related chapters

- [Testing a game](testing.md): checks for games that need a player, and
  [scripted and recorded input](testing.md#scripted-and-recorded-input) from the
  test's side.
- [Menus and screens](ui.md#menus): menus read the controller themselves.
- [Characters](characters.md) and [Camera](camera.md): the character motor and the
  follow camera take a stick and a port; [camera shake](camera/more-cameras.md#camera-shake) goes
  well with rumble.
- [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame): what
  makes a recording land on the same frames everywhere.
- [Platforms](PLATFORMS.md#a-window-on-the-pc-build): the PC build's window.
- [Reference](reference.md): [`Controllers`](reference.md#controllers),
  [`DeadZone`](reference.md#deadzone), [`Port`](reference.md#port),
  [`Actions`](reference.md#actions), [`ActionMap`](reference.md#actionmap),
  [`Action`](reference.md#action), [`Binding`](reference.md#binding),
  [`Recording`](reference.md#recording),
  [`RecordingError`](reference.md#recordingerror),
  [`self_play`](reference.md#self_play),
  [`self_play_asked`](reference.md#self_play_asked).
