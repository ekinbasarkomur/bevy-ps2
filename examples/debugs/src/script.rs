//! What the example does with the debugging tools, and the checks of it.
//!
//! Until [`END`] a script draws things and a recording holds the controller; after
//! that the tools are yours. Where a person plays (`bevy_ps2::self_play` is false) the
//! script does not run and the tools are theirs from the start.
use super::*;
use bevy_input::gamepad::GamepadButton::{
    self, DPadDown, DPadRight, LeftTrigger, LeftTrigger2, RightTrigger, RightTrigger2, Select,
    Start,
};
use bevy_math::Vec2;
use bevy_ps2::{
    CameraPriority, Controllers, DebugDraw, DebugOverlay, DebugPlugin, DebugTime, Display,
    FlyCamera, FrameStats, Port, Recording, View,
};
use bevy_time::{Real, Virtual};
use ps2_gs::readback::Snapshot;
use ps2_rt::test::Checks;

// ---------------------------------------------------------------- what is drawn

const RED: Color = Color(255, 0, 0);
const GREEN: Color = Color(0, 255, 0);
const BLUE: Color = Color(0, 80, 255);
const MAGENTA: Color = Color(255, 0, 255);
const YELLOW: Color = Color(255, 255, 0);
const GREY: Color = Color(60, 60, 60);
const ORANGE: Color = Color(255, 128, 0);
const CYAN: Color = Color(0, 255, 255);
const WHITE: Color = Color(255, 255, 255);
const PINK: Color = Color(255, 150, 200);
const VIOLET: Color = Color(160, 90, 255);

/// A line in the open.
const LINE: (Vec3, Vec3) = (Vec3::new(-6.0, 0.5, 3.0), Vec3::new(-3.0, 2.5, 3.0));
const CROSS: Vec3 = Vec3::new(0.0, 3.0, 0.0);
const DOT: Vec3 = Vec3::new(3.0, 4.0, 0.0);
const GRID: Vec3 = Vec3::new(0.0, 0.02, 0.0);
const RAY: (Vec3, Vec3) = (Vec3::new(4.0, 0.5, 3.0), Vec3::new(0.0, 2.0, 0.0));
const LABEL: Vec3 = Vec3::new(0.0, 4.2, 0.0);
/// A line behind the wall, as the game's camera sees it, and one lying on the ground.
const HIDDEN: (Vec3, Vec3) = (Vec3::new(3.0, 1.0, -3.0), Vec3::new(5.0, 1.0, -3.0));
const ON_GROUND: (Vec3, Vec3) = (Vec3::new(-2.0, 0.0, 5.0), Vec3::new(2.0, 0.0, 5.0));
/// In 2D: a line and a frame, in pixels from the centre of the screen.
const FLAT: (Vec2, Vec2) = (Vec2::new(-300.0, -200.0), Vec2::new(-200.0, -200.0));
const FRAME: (Vec2, Vec2) = (Vec2::new(250.0, -180.0), Vec2::new(40.0, 20.0));
/// More lines than there is room for.
const TOO_MANY: usize = 3000;

// ---------------------------------------------------------------- when

/// Frames of the script. What is done in a frame's `Update` is on screen, and checked,
/// at the start of the next frame.
const SHAPES: u32 = 8;
const DEPTH: u32 = 12;
const FLOOD: u32 = 16;
const SOLIDS: u32 = 20;
const IDLE: u32 = 23;
/// The recording is started here; the controller follows it from the frame after.
const PLAY: u32 = 26;
const HALF_HELD: u32 = PLAY + 1; // SELECT + L1 only, 3 frames
const OVERLAY_ON: u32 = HALF_HELD + 3; // and R1: 3 frames, then 5 of nothing
const OVERLAY_OFF: u32 = OVERLAY_ON + 8; // 2 frames, 3 of nothing
const FLY_ON: u32 = OVERLAY_OFF + 5; // SELECT + L2 + R2: 2 frames, 2 of nothing
const FLY_AHEAD: u32 = FLY_ON + 4; // left stick up
const FLY_TURN: u32 = FLY_AHEAD + AHEAD; // right stick right
const FLY_UP: u32 = FLY_TURN + TURN; // R1
const FLY_BOOST: u32 = FLY_UP + UP; // left stick up with R2, then 2 of nothing
const FLY_OFF: u32 = FLY_BOOST + BOOST + 2; // 2 frames, 3 of nothing
const PAUSE: u32 = FLY_OFF + 5; // SELECT + START: 2 frames, 8 of nothing
const STEP: u32 = PAUSE + 10; // SELECT + right, three times, 3 frames apart; 2 more
const STEP_API: u32 = STEP + 11; // five frames from code; 11 of nothing
const RESUME: u32 = STEP_API + 11; // SELECT + START: 2 frames, 3 of nothing
const SLOW: u32 = RESUME + 5; // slow motion from code
const SLOW_END: u32 = SLOW + 1 + SLOW_FRAMES;
const SLOW_KEY: u32 = SLOW_END + 4; // SELECT + down: 2 frames, 2 of nothing
const SLOW_KEY_OFF: u32 = SLOW_KEY + 4; // and again
const END: u32 = SLOW_KEY_OFF + 5;
/// How many frames each part of the flight lasts.
const AHEAD: u32 = 25;
const TURN: u32 = 25;
const UP: u32 = 10;
const BOOST: u32 = 5;
/// Frames in slow motion, and how slow.
const SLOW_FRAMES: u32 = 40;
const SLOW_SPEED: f32 = 0.25;

const OVERLAY: [GamepadButton; 3] = [Select, LeftTrigger, RightTrigger];
const FLY: [GamepadButton; 3] = [Select, LeftTrigger2, RightTrigger2];

/// The controller's part of the script.
fn recording() -> Recording {
    let step = |recording: Recording| recording.hold_all(&[Select, DPadRight], 1).wait(2);
    let recording = Recording::new()
        .hold_all(&[Select, LeftTrigger], 3)
        .hold_all(&OVERLAY, 3)
        .wait(5)
        .hold_all(&OVERLAY, 2)
        .wait(3)
        .hold_all(&FLY, 2)
        .wait(2)
        .stick(0.0, 1.0, AHEAD)
        .state(Vec2::ZERO, Vec2::X, &[], TURN)
        .hold(RightTrigger, UP)
        .state(Vec2::Y, Vec2::ZERO, &[RightTrigger2], BOOST)
        .wait(2)
        .hold_all(&FLY, 2)
        .wait(3)
        .hold_all(&[Select, Start], 2)
        .wait(8);
    step(step(step(recording)))
        .wait(2)
        .wait(11)
        .hold_all(&[Select, Start], 2)
        .wait(3)
        .wait(SLOW_END + 4 - SLOW)
        .hold_all(&[Select, DPadDown], 2)
        .wait(2)
        .hold_all(&[Select, DPadDown], 2)
        .wait(3)
}

/// What has happened so far, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// Checks made on the way, each on the frame it is about.
    results: Vec<(&'static str, bool)>,
    /// The checksum of the level's picture before anything was drawn over it.
    bare: u32,
    /// The frame's work time as the frame before had it: what the overlay shows.
    work_before: u32,
    /// The game's clock and the real one, in seconds, as the last `Update` saw them.
    game_seconds: f32,
    real_seconds: f32,
    /// Those, the count of frames the game's clock ran, and where the mover was, at a
    /// moment a check wants to compare with later.
    then: (f32, f32, u32, f32),
    /// Where the fly camera should be, worked out from what the recording held.
    expected: Option<FlyCamera>,
}

pub fn add(app: &mut App) {
    app.add_plugins(DebugPlugin)
        .init_resource::<Story>()
        .add_systems(Update, (direct, watch))
        .add_systems(First, checks);
}

/// Notes the clocks, for the checks.
fn watch(time: Res<Time>, real: Res<Time<Real>>, mut story: ResMut<Story>) {
    story.game_seconds = time.elapsed_secs();
    story.real_seconds = real.elapsed_secs();
}

/// Draws one of everything.
fn shapes(debug: &mut DebugDraw) {
    debug.grid(GRID, 8.0, 2.0, GREY);
    debug.line(LINE.0, LINE.1, RED);
    debug.cuboid(CRATE, CRATE_HALF, GREEN);
    debug.sphere(BALL, BALL_RADIUS, BLUE);
    debug.cross(CROSS, 1.0, MAGENTA);
    debug.point(DOT, YELLOW);
    debug.ray(RAY.0, RAY.1, ORANGE);
    debug.label_args(LABEL, WHITE, format_args!("HELLO {}", 42));
    debug.line(HIDDEN.0, HIDDEN.1, PINK);
    debug.line(ON_GROUND.0, ON_GROUND.1, VIOLET);
    debug.line_2d(FLAT.0, FLAT.1, CYAN);
    debug.rect_2d(FRAME.0, FRAME.1, CYAN);
}

/// The script's part: what is drawn in which frame, and what is asked of the clock.
fn direct(
    stats: Res<FrameStats>,
    mut debug: ResMut<DebugDraw>,
    mut clock: ResMut<DebugTime>,
    mut controllers: ResMut<Controllers>,
    time: Res<Time>,
    movers: Query<&Transform, With<Mover>>,
) {
    let frame = stats.frame;
    if frame > END || !bevy_ps2::self_play() {
        // The script is over (or, where a person plays, never started). Something to watch the clock by: a marker that crosses
        // the level by the game's clock, with that clock's seconds over it.
        if let Ok(mover) = movers.single() {
            let at = Vec3::new(mover.translation.x % 12.0 - 6.0, 1.0, 5.0);
            debug.cross(at, 0.6, YELLOW);
            debug.label_args(
                at + Vec3::Y * 0.6,
                WHITE,
                format_args!("{:.2} S", time.elapsed_secs()),
            );
        }
        return;
    }
    if frame == SHAPES {
        shapes(&mut debug);
    }
    if frame == DEPTH {
        debug.depth_test = true;
        shapes(&mut debug);
    }
    if frame == DEPTH + 1 {
        debug.depth_test = false;
    }
    if frame == FLOOD {
        for i in 0..TOO_MANY {
            let x = i as f32 / TOO_MANY as f32 * 16.0 - 8.0;
            debug.line(Vec3::new(x, 0.0, 8.0), Vec3::new(x, 3.0, -8.0), RED);
        }
    }
    (debug.colliders, debug.level) = (frame == SOLIDS, frame == SOLIDS);
    if frame == PLAY {
        // Nobody holds a controller in a test: a recording does.
        controllers.play(Port::ONE, recording());
    }
    if frame == STEP_API {
        clock.step(5);
    }
    if frame == SLOW {
        clock.set_speed(SLOW_SPEED);
    }
    if frame == SLOW_END {
        clock.set_speed(1.0);
    }
}

/// Whether a pixel is, give or take `slack` in each of red, green and blue, a colour.
fn close(pixel: u32, color: Color, slack: i32) -> bool {
    let part = |shift: u32| (pixel >> shift & 0xFF) as i32;
    (part(0) - color.0 as i32).abs() <= slack
        && (part(8) - color.1 as i32).abs() <= slack
        && (part(16) - color.2 as i32).abs() <= slack
}

/// The checks. Most are about one frame of the script and are made at the start of the
/// frame after, when that picture is on screen; all are reported at `END`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    view: Res<View>,
    debug: Res<DebugDraw>,
    overlay: Res<DebugOverlay>,
    camera: Res<FlyCamera>,
    (debug_clock, virtual_time, clock): (Res<DebugTime>, Res<Time<Virtual>>, Res<Clock>),
    mut story: ResMut<Story>,
    game_cameras: Query<&Transform, With<GameCamera>>,
    priorities: Query<&CameraPriority>,
    movers: Query<&Transform, With<Mover>>,
    everything: Query<Entity, Without<bevy_ecs::resource::IsResource>>,
) {
    let frame = stats.frame;
    if frame > END || !bevy_ps2::self_play() {
        return;
    }
    let work_before = core::mem::replace(&mut story.work_before, stats.work_micros);
    let (Ok(game_camera), Ok(mover)) = (game_cameras.single(), movers.single()) else {
        return;
    };
    let hz = if display.screen.height == 512 {
        50.0
    } else {
        60.0
    };
    let half = view.half_size();
    // Where a point of the world is on screen, in pixels from the top left.
    let pixel_of = |point: Vec3| {
        view.world_to_screen(point)
            .map(|at| Vec2::new(half.x + at.x, half.y - at.y))
    };
    // Whether the pixel at a place, or one right beside it, has exactly this colour.
    let lit = |snap: &Snapshot, at: Option<Vec2>, color: Color| {
        at.is_some_and(|at| {
            (-1..=1).any(|dy| {
                (-1..=1).any(|dx| {
                    let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
                    x >= 0
                        && y >= 0
                        && (x as u32) < snap.width
                        && (y as u32) < snap.height
                        && snap.pixel(x as u32, y as u32) == color.pixel()
                })
            })
        })
    };
    let middle = |(a, b): (Vec3, Vec3)| (a + b) / 2.0;
    let near = |a: Vec3, b: Vec3, by: f32| (a - b).length() < by;
    let now = (
        story.game_seconds,
        story.real_seconds,
        clock.frames,
        mover.translation.x,
    );
    macro_rules! note {
        ($name:expr, $ok:expr $(,)?) => {{
            let ok = $ok;
            story.results.push(($name, ok));
        }};
    }

    // ------------------------------------------------------------ drawing
    if frame == BARE_FRAME + 1 {
        story.bare = Snapshot::take(&display.screen).crc32();
        println!(
            "the level before anything is drawn over it: crc32 = {:#010x}",
            story.bare
        );
        note!("an idle debugger draws nothing", debug.drawn() == (0, 0));
    }
    if frame == SHAPES + 1 {
        let snap = Snapshot::take(&display.screen);
        note!(
            "a line is on the pixels between its ends",
            lit(&snap, pixel_of(LINE.0), RED)
                && lit(&snap, pixel_of(middle(LINE)), RED)
                && lit(&snap, pixel_of(LINE.0.lerp(LINE.1, 0.9)), RED)
                && !lit(&snap, pixel_of(middle(LINE) + Vec3::Y * 0.5), RED),
        );
        note!(
            "a box has its edges",
            lit(&snap, pixel_of(CRATE + Vec3::new(0.0, 0.5, 0.5)), GREEN)
                && lit(&snap, pixel_of(CRATE + Vec3::new(-0.5, 0.0, 0.5)), GREEN)
                && lit(&snap, pixel_of(CRATE + Vec3::new(0.5, 0.5, 0.0)), GREEN),
        );
        note!(
            "a ball is three circles",
            lit(&snap, pixel_of(BALL + Vec3::X * BALL_RADIUS), BLUE)
                && lit(&snap, pixel_of(BALL + Vec3::Y * BALL_RADIUS), BLUE)
                && lit(&snap, pixel_of(BALL + Vec3::Z * BALL_RADIUS), BLUE)
                && !lit(&snap, pixel_of(BALL), BLUE),
        );
        note!(
            "a cross and a dot are where they were put",
            lit(&snap, pixel_of(CROSS), MAGENTA)
                && lit(&snap, pixel_of(CROSS + Vec3::X * 0.4), MAGENTA)
                && lit(&snap, pixel_of(CROSS - Vec3::Y * 0.4), MAGENTA)
                && lit(&snap, pixel_of(DOT), YELLOW),
        );
        note!(
            "a grid has a line every step, and a ray ends in a dot",
            lit(&snap, pixel_of(GRID + Vec3::new(2.0, 0.0, 3.0)), GREY)
                && lit(&snap, pixel_of(GRID + Vec3::new(3.0, 0.0, 4.0)), GREY)
                && !lit(&snap, pixel_of(GRID + Vec3::new(3.0, 0.0, 3.0)), GREY)
                && lit(&snap, pixel_of(RAY.0 + RAY.1 * 0.5), ORANGE)
                && lit(&snap, pixel_of(RAY.0 + RAY.1), ORANGE),
        );
        // The label: white pixels in the row of text above its point, and nowhere
        // else in the sky around it.
        let label = pixel_of(LABEL).map(|at| {
            let mut inside = 0;
            for y in (at.y as u32 - 10)..(at.y as u32 - 2) {
                for x in (at.x as u32 - 32)..(at.x as u32 + 32) {
                    inside += close(snap.pixel(x, y), WHITE, 4) as u32;
                }
            }
            inside
        });
        println!("label: {label:?} white pixels");
        note!(
            "a label is written over its point",
            label.is_some_and(|inside| inside > 60 && inside < 64 * 8 / 2),
        );
        note!(
            "2D lines are on the pixels they name",
            snap.pixel((half.x - 250.0) as u32, (half.y + 200.0) as u32) == CYAN.pixel()
                && snap.pixel((half.x - 250.0) as u32, (half.y + 197.0) as u32) != CYAN.pixel()
                && lit(&snap, Some(half + Vec2::new(250.0 - 20.0, 180.0)), CYAN)
                && lit(&snap, Some(half + Vec2::new(250.0, 180.0 - 10.0)), CYAN),
        );
        note!(
            "by default a line shows through what is in front of it",
            lit(&snap, pixel_of(middle(HIDDEN)), PINK),
        );
        println!("drawn {:?}, left out {}", debug.drawn(), debug.dropped());
        // The grid is 10 lines, the box 12, the ball 48, the cross 3; and so on.
        note!(
            "everything asked for was drawn, and nothing left out",
            debug.drawn() == (10 + 1 + 12 + 48 + 3 + 1 + 2 + 2 + 1 + 4, 1) && debug.dropped() == 0,
        );
    }
    if frame == SHAPES + 2 {
        let crc = Snapshot::take(&display.screen).crc32();
        note!(
            "what was drawn is gone the frame after",
            crc == story.bare && debug.drawn() == (0, 0),
        );
    }
    if frame == DEPTH + 1 {
        let snap = Snapshot::take(&display.screen);
        note!(
            "with the depth test a line behind a wall is hidden",
            !lit(&snap, pixel_of(middle(HIDDEN)), PINK)
                && !lit(&snap, pixel_of(HIDDEN.0.lerp(HIDDEN.1, 0.25)), PINK),
        );
        note!(
            "and lines in the open and on the ground still show",
            lit(&snap, pixel_of(middle(LINE)), RED)
                && lit(&snap, pixel_of(middle(ON_GROUND)), VIOLET)
                && lit(&snap, pixel_of(ON_GROUND.0.lerp(ON_GROUND.1, 0.1)), VIOLET)
                && lit(&snap, pixel_of(CROSS), MAGENTA),
        );
    }
    if frame == FLOOD + 1 {
        let room = debug.capacity().0;
        println!(
            "flood: drawn {:?}, left out {}",
            debug.drawn(),
            debug.dropped()
        );
        note!(
            "more lines than there is room for: the rest is left out and counted",
            debug.drawn().0 as usize <= room
                && debug.drawn().0 > 1000
                && debug.dropped() as usize == TOO_MANY - room,
        );
    }
    if frame == SOLIDS + 1 {
        let snap = Snapshot::take(&display.screen);
        let (solid, trigger, level) =
            (debug.collider_color, debug.trigger_color, debug.level_color);
        note!(
            "colliders are shown: a box and a ball",
            lit(&snap, pixel_of(CRATE + Vec3::new(0.0, 0.5, 0.5)), solid)
                && lit(&snap, pixel_of(BALL + Vec3::X * BALL_RADIUS), solid)
                && lit(&snap, pixel_of(BALL - Vec3::Y * BALL_RADIUS), solid),
        );
        note!(
            "a trigger is shown in another colour",
            lit(
                &snap,
                pixel_of(DOOR + DOOR_HALF * Vec3::new(0.0, 1.0, 1.0)),
                trigger
            ) && lit(
                &snap,
                pixel_of(DOOR + DOOR_HALF * Vec3::new(1.0, 0.0, 1.0)),
                trigger
            ) && !lit(
                &snap,
                pixel_of(DOOR + DOOR_HALF * Vec3::new(0.0, 1.0, 1.0)),
                solid
            ),
        );
        note!(
            "the level's collision is shown: the wall's triangles",
            lit(&snap, pixel_of(Vec3::new(4.0, WALL.1.y, WALL.1.z)), level)
                && lit(&snap, pixel_of(Vec3::new(WALL.0.x, 1.25, WALL.1.z)), level)
                // (The diagonal that cuts its front in two triangles.)
                && lit(&snap, pixel_of(Vec3::new(4.0, 1.25, WALL.1.z)), level),
        );
    }
    if frame == IDLE + 1 {
        let crc = Snapshot::take(&display.screen).crc32();
        note!(
            "with nothing asked for the picture is the level's own",
            crc == story.bare && debug.drawn() == (0, 0) && debug.queued() == (0, 0),
        );
    }

    // ------------------------------------------------------------ the overlay
    if frame == OVERLAY_ON {
        note!(
            "two buttons of the three do not open the overlay",
            !overlay.shown,
        );
    }
    if frame == OVERLAY_ON + 6 {
        let snap = Snapshot::take(&display.screen);
        let readout = *overlay.readout();
        let (left, top, right, bottom) = readout.rect;
        println!("overlay: {readout:?}");
        note!(
            "SELECT + L1 + R1 opens the overlay, inside the safe area",
            overlay.shown
                && left == 32
                && top == 24
                && (right - left, bottom - top) == DebugOverlay::SIZE
                && snap.pixel(left as u32 + 1, top as u32 + 1) == DebugOverlay::PANEL.pixel()
                && snap.pixel(left as u32 - 1, top as u32 + 1) != DebugOverlay::PANEL.pixel(),
        );
        // Each bar: its track is there, and as much of it is filled as the readout says.
        let mut bars = true;
        for (phase, &length) in readout.bars.iter().enumerate() {
            let (x0, y0, x1, _) = readout.track(phase);
            let mut filled = 0;
            for x in x0..x1 {
                let pixel = snap.pixel(x as u32, y0 as u32 + 3);
                let bar = pixel == DebugOverlay::BAR.pixel() || pixel == DebugOverlay::OVER.pixel();
                let line = x == readout.budget_x() && pixel == DebugOverlay::BUDGET.pixel();
                bars &= bar || line || pixel == DebugOverlay::TRACK.pixel();
                // (The budget line is drawn over a bar that reaches it.)
                filled += (bar || (line && x - x0 < length)) as i32;
            }
            bars &= filled == length;
        }
        note!(
            "it has a bar for each part of the frame, and the budget line",
            bars
        );
        let profile = &stats.profile;
        note!(
            "the bars stand for the times in FrameStats",
            readout.micros
                == [
                    work_before,
                    profile.early_micros,
                    profile.update_micros,
                    profile.late_micros,
                    profile.collect_micros,
                    profile.cpu_micros,
                    profile.vu1_queue_micros,
                    profile.vu1_wait_micros,
                    stats.draw_2d_micros,
                ]
                && readout.budget_micros == if hz == 50.0 { 20_000 } else { 16_667 },
        );
        note!(
            "its counts are the engine's: triangles, meshes, memory, entities",
            readout.triangles == stats.triangles
                && readout.triangles > 20
                && readout.vu1_meshes == profile.vu1_meshes
                && readout.cpu_meshes == profile.cpu_meshes
                && readout.vu1_meshes + readout.cpu_meshes >= 3
                && readout.heap_used > 0
                && readout.heap_peak >= readout.heap_used
                // (Reading the picture back for these checks has since taken more.)
                && readout.heap_peak <= ps2_rt::heap::peak()
                && readout.vram_free_kb == display.free_texture_kb()
                && readout.entities == everything.iter().count() as u32
                && readout.entities < 20
                && readout.archetypes > 0,
        );
        // Its text: pixels in the panel that are none of its other colours.
        let mut ink = 0;
        for y in top..bottom {
            for x in left..right {
                let pixel = snap.pixel(x as u32, y as u32);
                ink += close(pixel, Color(232, 232, 232), 4) as u32;
            }
        }
        println!(
            "overlay: {ink} pixels of text; it cost {} us to draw",
            readout.cost_micros
        );
        note!("and they are written out", ink > 1500);
    }
    if frame == OVERLAY_OFF + 4 {
        let crc = Snapshot::take(&display.screen).crc32();
        note!(
            "the same buttons close it, and the picture is the level's own again",
            !overlay.shown && crc == story.bare,
        );
    }

    // ------------------------------------------------------------ the fly camera
    if frame == FLY_AHEAD {
        let eye = view.eye();
        note!(
            "SELECT + L2 + R2: the fly camera takes over from where the picture was",
            camera.active
                && camera
                    .entity()
                    .is_some_and(|eye| priorities.get(eye) == Ok(&CameraPriority(i32::MAX)))
                && near(eye.translation, EYE, 1e-3)
                && eye.rotation.angle_between(game_camera.rotation) < 2e-3,
        );
        note!(
            "while it flies the game's clock is stopped",
            virtual_time.is_paused(),
        );
        story.then = now;
        story.expected = Some(*camera);
    }
    // Where it should be after each part of the flight: the same steps, all at once.
    fn flown(
        story: &mut Story,
        sticks: (Vec2, Vec2),
        lift: f32,
        boosted: bool,
        seconds: f32,
    ) -> FlyCamera {
        let mut expected = story.expected.unwrap_or_default();
        expected.fly(sticks.0, sticks.1, lift, boosted, seconds);
        story.expected = Some(expected);
        expected
    }
    if frame == FLY_TURN {
        let expected = flown(
            &mut story,
            (Vec2::Y, Vec2::ZERO),
            0.0,
            false,
            AHEAD as f32 / hz,
        );
        println!(
            "flown to {} (expected {})",
            camera.position, expected.position
        );
        note!(
            "the left stick flies it the way it looks",
            near(camera.position, expected.position, 0.1)
                && camera.position.z < EYE.z - 2.0
                && camera.position.y < EYE.y - 0.5
                && near(view.eye().translation, camera.position, 1e-3),
        );
    }
    if frame == FLY_UP {
        let expected = flown(
            &mut story,
            (Vec2::ZERO, Vec2::X),
            0.0,
            false,
            TURN as f32 / hz,
        );
        println!("turned to {} (expected {})", camera.yaw, expected.yaw);
        note!(
            "the right stick turns it",
            (camera.yaw - expected.yaw).abs() < 0.03
                && expected.yaw < -0.5
                && view.eye().rotation.angle_between(camera.rotation()) < 2e-3,
        );
    }
    if frame == FLY_OFF {
        let before = flown(
            &mut story,
            (Vec2::ZERO, Vec2::ZERO),
            1.0,
            false,
            UP as f32 / hz,
        );
        let expected = flown(
            &mut story,
            (Vec2::Y, Vec2::ZERO),
            0.0,
            true,
            BOOST as f32 / hz,
        );
        println!(
            "flown to {} (expected {})",
            camera.position, expected.position
        );
        note!(
            "R1 lifts it, and R2 makes it faster",
            near(camera.position, expected.position, 0.15)
                && before.position.y > EYE.y - 3.0
                && (expected.position - before.position).length() > 1.5,
        );
        note!(
            "the game underneath did not move, and its camera was left alone",
            now.2 == story.then.2
                && now.3 == story.then.3
                && now.0 == story.then.0
                && now.1 > story.then.1 + 1.0
                && *game_camera == Transform::from_translation(EYE).looking_at(LOOK_AT, Vec3::Y),
        );
    }
    if frame == PAUSE {
        let eye = view.eye();
        note!(
            "the same buttons hand back: the fly camera is gone and the game goes on",
            !camera.active
                && camera.entity().is_none()
                && priorities.is_empty()
                && near(eye.translation, EYE, 1e-4)
                && !virtual_time.is_paused()
                && now.2 == story.then.2 + 4,
        );
    }

    // ------------------------------------------------------------ the clock
    if frame == PAUSE + 3 {
        story.then = now;
    }
    if frame == STEP {
        note!(
            "SELECT + START stops the game's clock, and the real one goes on",
            debug_clock.is_paused()
                && virtual_time.is_paused()
                && now.2 == story.then.2
                && now.3 == story.then.3
                && now.0 == story.then.0
                && now.1 > story.then.1 + 4.5 / hz,
        );
    }
    if frame == STEP_API {
        let moved = now.3 - story.then.3;
        println!(
            "three steps: {} frames, the mover went {moved} m",
            now.2 - story.then.2
        );
        note!(
            "three presses of SELECT + right are exactly three frames",
            now.2 == story.then.2 + 3
                && (moved - 3.0 * MOVER_SPEED / hz).abs() < 0.2 * MOVER_SPEED / hz
                && debug_clock.is_paused(),
        );
    }
    if frame == RESUME {
        note!(
            "a step of five frames from code is exactly five",
            now.2 == story.then.2 + 8 && debug_clock.is_paused() && virtual_time.is_paused(),
        );
    }
    if frame == SLOW {
        note!(
            "SELECT + START lets the clock run again",
            !debug_clock.is_paused() && !virtual_time.is_paused() && now.2 == story.then.2 + 12,
        );
        story.then = now;
    }
    if frame == SLOW_END {
        // One frame at full speed before it took hold, then the slow ones.
        let (game, real) = (now.0 - story.then.0, now.1 - story.then.1);
        let frames = SLOW_FRAMES as f32;
        println!("slow motion: {game} s of the game in {real} s");
        note!(
            "in slow motion the game's clock runs at a quarter of the real one",
            (game - (1.0 + frames * SLOW_SPEED) / hz).abs() < 0.6 / hz
                && (real - (1.0 + frames) / hz).abs() < 1.5 / hz
                && now.2 == story.then.2 + 1 + SLOW_FRAMES
                && virtual_time.relative_speed() == SLOW_SPEED,
        );
    }
    if frame == SLOW_END + 3 {
        note!(
            "and at its own speed again afterwards",
            virtual_time.relative_speed() == 1.0 && !virtual_time.is_paused(),
        );
    }
    if frame == SLOW_KEY + 2 {
        note!(
            "SELECT + down is slow motion too",
            debug_clock.speed() == 0.25 && virtual_time.relative_speed() == 0.25,
        );
    }
    if frame < END {
        return;
    }
    let mut t = Checks::new();
    for (name, ok) in story.results.iter() {
        t.check(name, *ok);
    }
    t.check(
        "and SELECT + down again ends it",
        debug_clock.speed() == 1.0 && virtual_time.relative_speed() == 1.0,
    );
    t.check(
        "after all that the picture is the level's own",
        Snapshot::take(&display.screen).crc32() == story.bare,
    );
    t.report(); // the test runner stops here; the tools are yours from now on
}
