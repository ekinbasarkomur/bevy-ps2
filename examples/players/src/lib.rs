//! Two players, two controllers: each moves a square of their own.
//!
//! The example to read for everything about input beyond one `Gamepad`:
//!
//! - **two controllers**: every `Gamepad` entity carries a [`Port`], which says whose it is;
//! - **an action map**: the game asks for [`MOVE`], [`HOP`], [`BUMP`] and [`SWAP`], never
//!   for a button ([`Actions`]). [`SWAP`] changes what [`HOP`] is bound to while the game
//!   runs, as an options screen would, for that player only;
//! - **rumble**: [`BUMP`] shakes that player's controller for a moment, with Bevy's
//!   `GamepadRumbleRequest`;
//! - **pressure**: where the controller measures it (a DualShock 2), the square grows
//!   with how hard [`HOP`]'s button is pressed;
//! - **a dead zone** on player 2's sticks ([`DeadZone`]);
//! - **recorded input**: for the first [`CHECK_TICK`] frames a [`Recording`] written in
//!   [`scripts`] plays in place of both controllers, which is what the automatic checks
//!   look at. After that the real controllers are in charge. In the PC's window and on
//!   the web page the real controllers are in charge from the start; F1 (or "Play by
//!   itself" on the page) starts the game again with the recording.
//!
//! Left stick or d-pad: move. ✕: hop (△ after START). ○: rumble. START: swap ✕ and △.
//! (Keyboard, on the web and in the PC's window: W A S D or arrows, Space (F after
//! Enter), V, Enter; a second gamepad is player 2.)
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{
    Gamepad, GamepadButton, GamepadConnectionEvent, GamepadRumbleIntensity, GamepadRumbleRequest,
};
use bevy_math::Vec2;
use bevy_ps2::{
    Action, Actions, Binding, ClearColor, Color, Controllers, DeadZone, Display, Port, Ps2Plugin,
    Quad, Recording, Text,
};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// What a player can do. The numbers only have to differ.
const MOVE: Action = Action(0);
const HOP: Action = Action(1);
const BUMP: Action = Action(2);
const SWAP: Action = Action(3);

const BACKGROUND: Color = Color(20, 24, 48);
const COLORS: [Color; 2] = [Color(255, 200, 40), Color(60, 200, 255)];
const SIZE: f32 = 32.0;
/// Pixels a square moves per frame with the stick pushed all the way. Per frame, not
/// per second, so that the checks see the same places on every machine.
const SPEED: f32 = 3.0;
/// Where the two squares start.
const START: [Vec2; 2] = [Vec2::new(-100.0, 0.0), Vec2::new(100.0, 0.0)];
/// How long and how strong [`BUMP`] rumbles: the large motor at half strength, the
/// small one on.
const RUMBLE: Duration = Duration::from_millis(100);
const STRONG: f32 = 0.5;
/// The frame (counted from 1) in which the checks run; the recordings end with it.
const CHECK_TICK: u32 = 60;

/// Which player a square or a counter belongs to: 0 or 1, as in [`Port`].
#[derive(Component)]
struct Player(u8);

#[derive(Component)]
struct Counter;

/// What happened so far, for the screen and for the checks.
#[derive(Resource, Default)]
struct Log {
    /// Frames so far; 1 in the first.
    tick: u32,
    hops: [u32; 2],
    plugged: [u32; 2],
    pulled: [u32; 2],
    /// The motors of both controllers one frame after player 1's rumble starts, and
    /// some frames after it should have ended.
    during: [(bool, u8); 2],
    after: [(bool, u8); 2],
    /// The same as the PC and web stand-in for the controller saw it.
    #[cfg(not(target_arch = "mips64"))]
    host_during: (bool, u8),
    /// Player 1's square while the script holds ✕.
    grown: f32,
    /// Player 2's place just before and after a stick inside the dead zone.
    rested: [Vec2; 2],
}

/// The recording played for player 1, kept to compare with what is recorded back.
#[derive(Resource)]
struct Script(Recording);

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

/// What the two players do for the first [`CHECK_TICK`] frames. The numbers at the
/// right are the frames each step covers.
fn scripts() -> [Recording; 2] {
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
    [one, two]
}

fn setup(
    mut commands: Commands,
    mut actions: ResMut<Actions>,
    mut controllers: ResMut<Controllers>,
    display: Res<Display>,
) {
    // The same bindings for both players to start with.
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(HOP, Binding::Button(GamepadButton::South));
    actions.bind(BUMP, Binding::Button(GamepadButton::East));
    actions.bind(SWAP, Binding::Button(GamepadButton::Start));

    controllers.enable_pressure();
    controllers.set_dead_zone(Port::TWO, DeadZone::new(0.2, 0.9));

    // The script plays in place of both controllers; player 1's is recorded back.
    let [one, two] = scripts();
    if bevy_ps2::self_play() {
        controllers.record(Port::ONE, one.frames() as usize);
        controllers.play(Port::ONE, one.clone());
        controllers.play(Port::TWO, two);
    }
    commands.insert_resource(Script(one));

    let top = display.screen.height as f32 / 2.0;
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
}

/// Counts frames and what the controllers do, and notes what the checks ask about.
fn watch(
    mut log: ResMut<Log>,
    mut connections: MessageReader<GamepadConnectionEvent>,
    controllers: Res<Controllers>,
    ports: Query<&Port>,
    squares: Query<(&Player, &Transform, &Quad), Without<Counter>>,
) {
    log.tick += 1;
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
    let motors = [controllers.rumble(Port::ONE), controllers.rumble(Port::TWO)];
    match log.tick {
        35 => {
            log.during = motors;
            #[cfg(not(target_arch = "mips64"))]
            {
                log.host_during = ps2_pad::host::rumble(0);
            }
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
}

/// The game: every player's actions move, grow and count for their own square.
fn play(
    mut actions: ResMut<Actions>,
    mut log: ResMut<Log>,
    mut rumbles: MessageWriter<GamepadRumbleRequest>,
    display: Res<Display>,
    gamepads: Query<(Entity, &Port), With<Gamepad>>,
    mut squares: Query<(&Player, &mut Transform, &mut Quad)>,
) {
    let limit = Vec2::new(320.0, display.screen.height as f32 / 2.0) - SIZE;
    for (player, mut at, mut quad) in &mut squares {
        let port = Port(player.0);
        let me = actions.player(port);

        let place = at.translation.truncate() + me.axis(MOVE) * SPEED;
        at.translation = place.clamp(-limit, limit).extend(1.0);
        // 1 for a pressed button, or how hard it is pressed where the controller says.
        quad.size.y = SIZE * (1.0 + me.value(HOP));
        if me.just_pressed(HOP) {
            log.hops[player.0 as usize] += 1;
        }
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
    }
}

/// Writes each player's hops on the screen when the number changes.
fn show(log: Res<Log>, mut shown: Local<[u32; 2]>, mut counters: Query<(&Player, &mut Text)>) {
    if *shown == log.hops && log.tick > 1 {
        return;
    }
    *shown = log.hops;
    for (player, mut text) in &mut counters {
        let who = player.0 as usize;
        text.text = format!("P{} HOPS {}", who + 1, log.hops[who]);
    }
}

/// Runs once, in frame [`CHECK_TICK`], the last one of the recordings.
#[allow(clippy::too_many_arguments)]
fn checks(
    log: Res<Log>,
    script: Res<Script>,
    actions: Res<Actions>,
    display: Res<Display>,
    mut controllers: ResMut<Controllers>,
    gamepads: Query<&Port, With<Gamepad>>,
    squares: Query<(&Player, &Transform), Without<Counter>>,
) {
    if log.tick != CHECK_TICK || !bevy_ps2::self_play() {
        return;
    }
    let mut at = START;
    for (player, transform) in &squares {
        at[player.0 as usize] = transform.translation.truncate();
    }
    println!(
        "frame {}: squares at {:?} and {:?}, hops {:?}, plugged in {:?}, pulled out {:?}, motors {:?} then {:?}",
        log.tick, at[0], at[1], log.hops, log.plugged, log.pulled, log.during, log.after
    );
    let mut t = Checks::new();
    let near = |a: Vec2, b: Vec2| (a - b).length() < 0.01;

    t.check(
        "both controllers are gamepads, each with its port",
        gamepads.iter().count() == 2
            && gamepads.iter().any(|port| *port == Port::ONE)
            && gamepads.iter().any(|port| *port == Port::TWO),
    );
    t.check(
        "player 1 went right on the stick and down on the d-pad",
        near(at[0], Vec2::new(-40.0, -30.0)),
    );
    t.check(
        "player 2 went left on the d-pad and up on the stick",
        near(at[1], Vec2::new(70.0, 30.0)),
    );
    t.check(
        "a stick inside the dead zone moves nothing",
        near(log.rested[0], log.rested[1]) && near(log.rested[0], Vec2::new(70.0, 30.0)),
    );
    t.check(
        "a held button is one hop, a second press another",
        log.hops[0] == 2,
    );
    t.check(
        "after the swap player 2 hops on the other button only",
        log.hops[1] == 2
            && actions
                .player(Port::TWO)
                .bindings(HOP)
                .eq([Binding::Button(GamepadButton::North)]),
    );
    t.check(
        "the swap left player 1's bindings alone",
        actions
            .player(Port::ONE)
            .bindings(HOP)
            .eq([Binding::Button(GamepadButton::South)]),
    );
    t.check(
        "player 2 plugged in late, was pulled out once and came back",
        log.plugged == [1, 2] && log.pulled == [0, 1],
    );
    t.check(
        "a pressed button without pressure reads 1",
        log.grown == SIZE * 2.0,
    );
    let wanted = (true, (STRONG * 255.0 + 0.5) as u8);
    t.check(
        "the rumble reaches player 1's motors and nobody else's",
        log.during == [wanted, (false, 0)],
    );
    // On the console the motors are a real controller's: what it was told is not read back.
    #[cfg(not(target_arch = "mips64"))]
    t.check(
        "the stand-in for the controller got the same request",
        log.host_during == wanted,
    );
    t.check(
        "the rumble stops when its time is up",
        log.after == [(false, 0); 2],
    );
    let recorded = controllers.stop_recording(Port::ONE);
    t.check(
        "what was recorded is what was played",
        recorded.is_some_and(|recorded| {
            recorded.frames() == CHECK_TICK && recorded.to_bytes() == script.0.to_bytes()
        }),
    );
    t.check(
        "both recordings are still playing in their last frame",
        controllers.playing(Port::ONE) && controllers.playing(Port::TWO),
    );
    // The picture of the frame before: player 2 has been standing still for a while.
    let snap = Snapshot::take(&display.screen);
    let (x, y) = (320 + 70, display.screen.height / 2 - 30);
    t.check(
        "player 2's square is drawn where it stands",
        snap.pixel(x, y) == COLORS[1].pixel() && snap.pixel(x + 40, y) == BACKGROUND.pixel(),
    );
    t.report(); // the test runner stops here; the game keeps running
}
