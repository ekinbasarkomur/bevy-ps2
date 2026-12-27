//! Platformer: bodies on a tile map, moved by components alone. No system here asks the
//! map whether a place is free: each body has a [`TileBody`], something writes what it
//! wants into its [`Move2d`], and the engine moves it and stops it at the tiles.
//!
//! - **the hero** (yellow): `control` copies the controller into its `Move2d`. The jump
//!   forgives: just after walking off an edge it is still made (coyote time), pressed
//!   just before landing it is made on landing (buffered), and it is as high as the
//!   button is held (variable). Planks are passed from below and dropped through
//!   (down and ✕), the ladder is climbed with up and down;
//! - **the enemy** (red): `patrol` writes the same component from its [`TileContact`]:
//!   it turns round at a wall and at the end of its floor;
//! - **the crate, the stone and the dart** (brown, grey, white): a `TileBody` and no
//!   `Move2d`. The crate falls and lies there. The stone starts at 40 000 pixels a
//!   second downwards and the dart at 30 000 sideways, 800 and 600 pixels in one frame:
//!   neither passes through a tile;
//! - **the bug** (green, in the room at the top left): a body seen from above, with no
//!   gravity. `wander` pushes it along the room's walls, round and round. The room is a
//!   second tile map, and the bug moves on that one only.
//!
//! What they do comes back as components and messages: `tally` counts [`TileJumped`],
//! [`TileLanded`] and [`TileBumped`].
//!
//! Left stick or d-pad: walk, and up and down on the ladder. ✕: jump (hold for a
//! higher one). Down and ✕: drop through a plank. (Keyboard, on the web and in the
//! PC's window: W A S D, Space is ✕.)
//!
//! On the console and in the tests a recorded controller plays the first
//! [`CHECK_FRAME`] frames. While it does, every frame counts as a fiftieth of a second
//! whatever the clock says (Bevy's `TimeUpdateStrategy`), so that the automatic checks
//! see the same thing on every machine, PAL or NTSC. Then the clock runs again and the
//! hero is yours. In the PC's window and on the web page the controller is the
//! player's from the start; F1 (or "Play by itself" on the page) starts the recording
//! from the beginning.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    ClearColor, Color, Controllers, Display, FrameStats, Move2d, Port, Ps2Plugin, Quad, Recording,
    SpriteSheet, Text, TileBody, TileBumped, TileContact, TileJumped, TileKinds, TileLanded,
    TileMap, TileSide,
};
use bevy_time::{Time, TimeUpdateStrategy};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(120, 180, 235);

/// The tile numbers: their pictures are drawn by [`tile_texel`].
const GRASS: u16 = 1;
const EARTH: u16 = 2;
const STONE: u16 = 3;
/// A plank: passed from below, stood on from above.
const PLANK: u16 = 4;
const LADDER: u16 = 5;
/// The ladder's last tile: a ladder and a plank at once, so that the hero can stand at
/// the top and climb down through it.
const LADDER_TOP: u16 = 6;
/// The room's floor, seen from above: nothing to bump into.
const BOARDS: u16 = 7;

/// The level, 20 by 16 tiles of 32 pixels: a whole PAL screen.
/// `G` grass, `E` earth, `#` stone, `=` plank, `H` ladder, `T` its top.
const LEVEL: [&str; 16] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "............T===....",
    "............H.......",
    "....===.....H.....#.",
    "#...........H.....#.",
    "GGGGGGGG..GGGGGGGGGG",
    "EEEEEEEE..EEEEEEEEEE",
    "EEEEEEEE..EEEEEEEEEE",
];
const TILE: f32 = 32.0;
/// The level's top-left corner in the world.
const CORNER: Vec2 = Vec2::new(-320.0, 256.0);
/// The top of the ground, of the low plank and of the high planks.
const GROUND: f32 = CORNER.y - 13.0 * TILE;
const LOW_PLANK: f32 = CORNER.y - 11.0 * TILE;
const HIGH_PLANKS: f32 = CORNER.y - 9.0 * TILE;
/// The left side of the stone post on the right, and the right side of the one on the left.
const POST: f32 = CORNER.x + 18.0 * TILE;
const LEFT_POST: f32 = CORNER.x + TILE;
/// Where the ground ends at the pit.
const PIT: f32 = CORNER.x + 8.0 * TILE;

/// The room seen from above, 8 by 6 tiles of 16 pixels: walls round a floor.
const ROOM: [&str; 6] = [
    "########", "#......#", "#......#", "#......#", "#......#", "########",
];
const ROOM_TILE: f32 = 16.0;
const ROOM_CORNER: Vec2 = Vec2::new(-304.0, 240.0);

/// Half the size of each body, in pixels.
const HERO: Vec2 = Vec2::new(10.0, 14.0);
const ENEMY: Vec2 = Vec2::new(9.0, 9.0);
const CRATE: Vec2 = Vec2::new(8.0, 8.0);
const STONE_HALF: Vec2 = Vec2::new(6.0, 6.0);
const DART: Vec2 = Vec2::new(4.0, 4.0);
const BUG: Vec2 = Vec2::new(5.0, 5.0);
/// Where the hero starts: standing on the ground.
const HERO_START: Vec2 = Vec2::new(-241.0, GROUND + HERO.y);
/// How far the bug can go inside its room: its middle, from corner to corner.
const BUG_LOW: Vec2 = Vec2::new(
    ROOM_CORNER.x + ROOM_TILE + BUG.x,
    ROOM_CORNER.y - 5.0 * ROOM_TILE + BUG.y,
);
const BUG_HIGH: Vec2 = Vec2::new(
    ROOM_CORNER.x + 7.0 * ROOM_TILE - BUG.x,
    ROOM_CORNER.y - ROOM_TILE - BUG.y,
);

/// The script's frames, counted from its start: where each part ends and what is
/// checked there.
mod at {
    /// The stone and the dart have been stopped; the hero stands where it was put.
    pub const STANDS: u32 = 20;
    /// Jumped up through the low plank from under it, and standing on it.
    pub const ON_PLANK: u32 = 97;
    /// A tap of the button: a low jump.
    pub const TAPPED: u32 = 137;
    /// The button held: a full one.
    pub const HELD: u32 = 187;
    /// Dropped through the plank with down and ✕.
    pub const DROPPED: u32 = 217;
    /// Walked off the edge of the pit; ✕ comes four frames later, in the air.
    pub const COYOTE_PRESS: u32 = 251;
    pub const COYOTE_RISING: u32 = 254;
    /// Landed on the far side.
    pub const ACROSS: u32 = 300;
    /// A jump in place; ✕ again four frames before it lands.
    pub const BUFFER_PRESS: u32 = 332;
    pub const BUFFERED: u32 = 380;
    /// On the ladder.
    pub const CLIMBING: u32 = 420;
    /// Standing on its top.
    pub const TOP: u32 = 465;
    /// Along the high planks, off their end, down to the ground and against the post.
    pub const POST: u32 = 552;
}
const CHECK_FRAME: u32 = 570;
/// The script's clock: one PAL frame a frame, on every machine.
const SCRIPT_CLOCK: TimeUpdateStrategy =
    TimeUpdateStrategy::ManualDuration(Duration::from_millis(20));

/// What the recorded controller does, part by part (the frames above).
fn script() -> Recording {
    use GamepadButton::South;
    let (right, up, down) = (Vec2::X, Vec2::Y, Vec2::NEG_Y);
    Recording::new()
        .wait(20) // 0: stands
        .stick(1.0, 0.0, 32) // 20: to under the low plank
        .wait(5) // 52
        .hold(South, 20) // 57: up through it
        .wait(20) // 77: and down on to it
        .hold(South, 1) // 97: a tap
        .wait(39) // 98
        .hold(South, 25) // 137: held
        .wait(25) // 162
        .state(down, Vec2::ZERO, &[South], 5) // 187: down and ✕: through the plank
        .wait(25) // 192
        .stick(1.0, 0.0, 34) // 217: off the edge of the pit
        .state(right, Vec2::ZERO, &[South], 15) // 251: ✕ in the air: coyote time
        .stick(1.0, 0.0, 25) // 266: over the pit
        .wait(9) // 291
        .hold(South, 20) // 300: a jump in place
        .wait(12) // 320
        .hold(South, 1) // 332: ✕ again before landing: buffered
        .wait(47) // 333
        .state(up, Vec2::ZERO, &[], 80) // 380: up the ladder
        .wait(5) // 460
        .stick(1.0, 0.0, 46) // 465: along the planks and off their end
        .wait(25) // 511: straight down
        .stick(1.0, 0.0, 20) // 536: to the post
        .wait(14) // 556
}

/// Who a body is: for the words on the screen and the counts.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Cast {
    Hero = 0,
    Enemy = 1,
    Crate = 2,
    Stone = 3,
    Dart = 4,
    Bug = 5,
}
const CAST: usize = 6;

/// The room's tile map.
#[derive(Component)]
struct Room;

#[derive(Component)]
struct Hud;

/// The run so far, for the checks. The lists are by [`Cast`].
#[derive(Resource, Default)]
struct Story {
    /// The frame the recording started on, if it has.
    start: Option<u32>,
    jumped: [u32; CAST],
    landed: [u32; CAST],
    /// The fastest landing of each, in pixels a second.
    hardest: [f32; CAST],
    /// Bumps of the hero by side: floor, ceiling, left, right.
    bumps: [u32; 4],
    /// The highest the hero's middle has been since the checks last asked.
    peak: f32,
    /// How high the tap took it.
    tap: f32,
    /// The enemy's turns at a wall and at a ledge, and the lowest it has been.
    wall_turns: u32,
    ledge_turns: u32,
    enemy_low: f32,
    /// The bug's turns, and the corners of where it has been.
    bug_turns: u32,
    bug_low: Vec2,
    bug_high: Vec2,
    /// How often each one's `TileContact` was seen changed.
    changes: [u32; CAST],
    results: Vec<(&'static str, bool)>,
}

fn main() {
    println!("platformer");
    App::new()
        .add_plugins(Ps2Plugin)
        .init_resource::<TimeUpdateStrategy>()
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                start_script,
                control,
                patrol,
                wander,
                rescue,
                tally,
                watch,
                hud,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

/// A pixel as the graphics chip stores it: alpha 0x80 is opaque, 0 transparent.
const fn pixel(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16 | 0x80 << 24
}

/// One texel of a tile's 16 by 16 picture.
fn tile_texel(tile: u16, x: u32, y: u32) -> u32 {
    let speck = (x * 7 + y * 13) % 11 == 0;
    match tile {
        GRASS if y < 4 => pixel(80, 170 + 20 * (x % 2), 70),
        GRASS | EARTH if speck => pixel(120, 85, 50),
        GRASS | EARTH => pixel(145, 105, 65),
        STONE if x % 8 == 0 || y % 8 == 0 => pixel(95, 95, 105),
        STONE => pixel(135, 135, 150),
        // A plank fills the top of its cell only: what is under it is air.
        PLANK if y < 5 => pixel(170 - 20 * (y / 4), 120, 70),
        // Two rails and a rung every four texels; the top has a plank across it.
        LADDER_TOP if y < 3 => pixel(170, 120, 70),
        LADDER | LADDER_TOP if x == 3 || x == 12 || (y % 4 == 1 && x > 3 && x < 12) => {
            pixel(110, 75, 40)
        }
        BOARDS if x == 0 => pixel(150, 125, 95),
        BOARDS => pixel(185, 160, 125),
        _ => 0,
    }
}

/// The tile sheet, 64 by 32: four tiles to a row, two rows.
fn tile_sheet() -> Vec<u32> {
    let mut sheet = vec![0u32; 64 * 32];
    for tile in 1..=8u32 {
        let (left, top) = ((tile - 1) % 4 * 16, (tile - 1) / 4 * 16);
        for y in 0..16 {
            for x in 0..16 {
                sheet[((top + y) * 64 + left + x) as usize] = tile_texel(tile as u16, x, y);
            }
        }
    }
    sheet
}

/// A tile map from rows of letters.
fn map_of(sheet: SpriteSheet, size: f32, rows: &[&str]) -> TileMap {
    let mut map = TileMap::new(
        sheet,
        (size as u32, size as u32),
        rows[0].len() as u32,
        rows.len() as u32,
    );
    for (row, line) in rows.iter().enumerate() {
        for (column, letter) in line.bytes().enumerate() {
            let tile = match letter {
                b'G' => GRASS,
                b'E' => EARTH,
                b'#' => STONE,
                b'=' => PLANK,
                b'H' => LADDER,
                b'T' => LADDER_TOP,
                _ => 0,
            };
            map.set_tile(column as u32, row as u32, tile);
        }
    }
    map
}

fn setup(
    mut commands: Commands,
    mut display: ResMut<Display>,
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    mut clock: ResMut<TimeUpdateStrategy>,
) {
    let tiles = display.load_texture(64, 32, &tile_sheet());
    let tiles = SpriteSheet::grid(tiles, 16, 16, 4, 2);

    // The level. Which numbers are solid the map says itself; which are planks and
    // ladders is said by a `TileKinds` beside it.
    commands.spawn((
        map_of(tiles, TILE, &LEVEL).with_solid(&[GRASS, EARTH, STONE]),
        TileKinds::new()
            .one_way(&[PLANK, LADDER_TOP])
            .ladder(&[LADDER, LADDER_TOP]),
        Transform::from_xyz(CORNER.x, CORNER.y, 1.0),
    ));
    // The room, a second map: a floor of boards inside stone walls.
    let mut room = map_of(tiles, ROOM_TILE, &ROOM).with_solid(&[STONE]);
    for row in 1..5 {
        for column in 1..7 {
            room.set_tile(column, row, BOARDS);
        }
    }
    let room = commands
        .spawn((
            Room,
            room,
            Transform::from_xyz(ROOM_CORNER.x, ROOM_CORNER.y, 1.5),
        ))
        .id();
    spawn_cast(&mut commands, room);

    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 24.0 - display.screen.height as f32 / 2.0, 10.0),
    ));
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script());
        story.start = Some(0);
        *clock = SCRIPT_CLOCK;
    }
}

/// Everyone at their starting places. `room` is the room's tile map.
fn spawn_cast(commands: &mut Commands, room: Entity) {
    let quad = |half: Vec2, color: Color| Quad {
        size: half * 2.0,
        color,
    };
    let at = |place: Vec2| Transform::from_xyz(place.x, place.y, 2.0);

    // The hero: `control` copies the controller into its `Move2d`. The jump's height
    // follows the button; coyote time and the buffer are the usual tenth of a second.
    commands.spawn((
        Cast::Hero,
        Move2d::default().variable(),
        TileBody::new(HERO),
        quad(HERO, Color(245, 205, 60)),
        at(HERO_START),
    ));
    // The enemy: slower, and it never jumps. `patrol` turns it round.
    commands.spawn((
        Cast::Enemy,
        Move2d {
            wish: Vec2::NEG_X,
            speed: 60.0,
            ..Move2d::default()
        },
        TileBody::new(ENEMY),
        quad(ENEMY, Color(220, 70, 60)),
        at(Vec2::new(-200.0, GROUND + ENEMY.y)),
    ));
    // Three bodies without a `Move2d`. The crate falls from where it is.
    commands.spawn((
        Cast::Crate,
        TileBody::new(CRATE),
        quad(CRATE, Color(160, 115, 70)),
        at(Vec2::new(216.0, 60.0)),
    ));
    // The stone comes down at 800 pixels a frame on to the high planks, which are
    // five texels thick in the picture and one tile to the engine.
    commands.spawn((
        Cast::Stone,
        TileBody {
            velocity: Vec2::new(0.0, -40_000.0),
            ..TileBody::new(STONE_HALF).falling(1200.0, f32::INFINITY)
        },
        quad(STONE_HALF, Color(120, 120, 130)),
        at(Vec2::new(150.0, 200.0)),
    ));
    // The dart flies at 600 pixels a frame along the ground, over the pit, into the
    // post, which is one tile thick. No gravity: it is a body "seen from above".
    commands.spawn((
        Cast::Dart,
        TileBody {
            velocity: Vec2::new(30_000.0, 0.0),
            ..TileBody::top_down(DART)
        },
        quad(DART, Color(250, 250, 250)),
        at(Vec2::new(-250.0, GROUND + HERO.y)),
    ));
    // The bug, seen from above, on the room's map only.
    commands.spawn((
        Cast::Bug,
        Move2d {
            wish: Vec2::X,
            speed: 80.0,
            ..Move2d::default()
        },
        TileBody::top_down(BUG).on(room),
        quad(BUG, Color(70, 190, 90)),
        at(Vec2::new(BUG_LOW.x, BUG_HIGH.y)),
    ));
}

/// F1 (or "Play by itself") once the game has begun: the recording from the start,
/// with everyone back where they began.
fn start_script(
    mut commands: Commands,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    cast: Query<Entity, With<Cast>>,
    rooms: Query<Entity, With<Room>>,
    mut clock: ResMut<TimeUpdateStrategy>,
) {
    // The script is over: the real clock again.
    let over = story
        .start
        .is_none_or(|start| stats.frame > start + CHECK_FRAME);
    if over && !matches!(*clock, TimeUpdateStrategy::Automatic) {
        *clock = TimeUpdateStrategy::Automatic;
    }
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    *clock = SCRIPT_CLOCK;
    let Ok(room) = rooms.single() else {
        return;
    };
    controllers.play(Port::ONE, script());
    *story = Story {
        start: Some(stats.frame + 1),
        ..Story::default()
    };
    for entity in &cast {
        commands.entity(entity).despawn();
    }
    spawn_cast(&mut commands, room);
}

/// The hero's part: the controller, copied into the `Move2d`. That is all.
fn control(gamepads: Query<&Gamepad>, mut heroes: Query<(&Cast, &mut Move2d)>) {
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    for (who, mut intent) in &mut heroes {
        if *who != Cast::Hero {
            continue;
        }
        let mut stick = pad.left_stick();
        if stick.length_squared() < 0.04 {
            stick = pad.dpad();
        }
        // Down and ✕ is a drop through a plank, not a jump.
        let drop = stick.y < -0.5 && pad.pressed(GamepadButton::South);
        intent.wish = stick;
        intent.drop_through = drop;
        intent.jump = pad.just_pressed(GamepadButton::South) && !drop;
        intent.jump_held = pad.pressed(GamepadButton::South);
    }
}

/// The enemy's part: the same component, written from what it touches. At a wall and
/// at the end of its floor it turns round.
fn patrol(mut enemies: Query<(&Cast, &mut Move2d, &TileContact)>, mut story: ResMut<Story>) {
    for (who, mut intent, contact) in &mut enemies {
        if *who != Cast::Enemy {
            continue;
        }
        let going_left = intent.wish.x < 0.0;
        let (wall, ledge) = if going_left {
            (contact.left, contact.ledge_left)
        } else {
            (contact.right, contact.ledge_right)
        };
        if wall || ledge {
            intent.wish.x = if going_left { 1.0 } else { -1.0 };
            story.wall_turns += wall as u32;
            story.ledge_turns += (ledge && !wall) as u32;
        }
    }
}

/// The bug's part: along a wall until the next one stops it, then a quarter turn.
fn wander(mut bugs: Query<(&Cast, &mut Move2d, &TileContact)>, mut story: ResMut<Story>) {
    for (who, mut intent, contact) in &mut bugs {
        if *who != Cast::Bug {
            continue;
        }
        let wish = intent.wish;
        let stopped = (wish.x > 0.0 && contact.right)
            || (wish.x < 0.0 && contact.left)
            || (wish.y > 0.0 && contact.ceiling)
            || (wish.y < 0.0 && contact.floor);
        if stopped {
            // Right, down, left, up: clockwise on the screen.
            intent.wish = Vec2::new(wish.y, -wish.x);
            story.bug_turns += 1;
        }
    }
}

/// Into the pit: back to the start.
fn rescue(mut bodies: Query<(&Cast, &mut Transform, &mut TileBody)>) {
    for (who, mut at, mut body) in &mut bodies {
        if at.translation.y < -400.0 {
            let start = if *who == Cast::Hero {
                HERO_START
            } else {
                Vec2::new(-200.0, 0.0)
            };
            (at.translation.x, at.translation.y) = (start.x, start.y);
            body.velocity = Vec2::ZERO;
        }
    }
}

/// Counts the messages of the frame before, by who they are about.
fn tally(
    mut jumped: MessageReader<TileJumped>,
    mut landed: MessageReader<TileLanded>,
    mut bumped: MessageReader<TileBumped>,
    cast: Query<&Cast>,
    mut story: ResMut<Story>,
) {
    for jump in jumped.read() {
        if let Ok(&who) = cast.get(jump.entity) {
            story.jumped[who as usize] += 1;
        }
    }
    for landing in landed.read() {
        if let Ok(&who) = cast.get(landing.entity) {
            story.landed[who as usize] += 1;
            story.hardest[who as usize] = story.hardest[who as usize].max(landing.speed);
        }
    }
    for bump in bumped.read() {
        if cast.get(bump.entity) == Ok(&Cast::Hero) {
            let side = match bump.side {
                TileSide::Floor => 0,
                TileSide::Ceiling => 1,
                TileSide::Left => 2,
                TileSide::Right => 3,
            };
            story.bumps[side] += 1;
        }
    }
}

/// Follows where everyone is, and sees each change of contact once:
/// `Changed<TileContact>` finds only the bodies that touch something else than before.
fn watch(
    changed: Query<&Cast, Changed<TileContact>>,
    all: Query<(&Cast, &Transform)>,
    mut story: ResMut<Story>,
) {
    for &who in &changed {
        story.changes[who as usize] += 1;
    }
    for (&who, at) in &all {
        let place = at.translation.truncate();
        match who {
            Cast::Hero => story.peak = story.peak.max(place.y),
            Cast::Enemy => story.enemy_low = story.enemy_low.min(place.y),
            Cast::Bug => {
                story.bug_low = story.bug_low.min(place);
                story.bug_high = story.bug_high.max(place);
            }
            _ => {}
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    heroes: Query<(&Cast, &TileContact)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let mut doing = "IN THE AIR";
    for (who, contact) in &heroes {
        if *who == Cast::Hero {
            if contact.climbing {
                doing = "CLIMBING";
            } else if contact.floor {
                doing = "STANDING";
            }
        }
    }
    text.text = format!(
        "{}  JUMPS {}  LANDINGS {}",
        doing, story.jumped[0], story.landed[0]
    );
}

/// Runs at the start of every frame: checks each part at its frame, and reports at
/// [`CHECK_FRAME`].
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    mut story: ResMut<Story>,
    cast: Query<(&Cast, &Transform, &TileBody, &TileContact, Has<Move2d>)>,
) {
    let Some(start) = story.start else {
        return;
    };
    let Some(frame) = stats.frame.checked_sub(start) else {
        return;
    };
    if frame > CHECK_FRAME {
        return;
    }
    let find = |wanted: Cast| {
        cast.iter()
            .find(|found| *found.0 == wanted)
            .map(|(_, at, body, contact, _)| (at.translation.truncate(), *body, *contact))
    };
    let (Some(hero), Some(enemy), Some(bug)) =
        (find(Cast::Hero), find(Cast::Enemy), find(Cast::Bug))
    else {
        return;
    };
    let (place, body, contact) = hero;
    let story = &mut *story;
    if frame == 0 {
        (story.bug_low, story.bug_high) = (bug.0, bug.0);
        story.peak = place.y;
    }
    let mut results = core::mem::take(&mut story.results);
    let mut note = |name: &'static str, ok: bool| {
        if !ok {
            println!(
                "frame {frame}: {name}: hero {place:?}, velocity {:?}, {contact:?}",
                body.velocity
            );
        }
        results.push((name, ok));
    };
    let standing = |on: f32| contact.floor && place.y == on + HERO.y;
    let (jumps, landings) = (story.jumped[0], story.landed[0]);
    match frame {
        at::STANDS => {
            note(
                "the hero stands where it was put, and that was not a landing",
                standing(GROUND) && place.x == HERO_START.x && landings == 0,
            );
            let stone = find(Cast::Stone).map(|found| found.0);
            let dart = find(Cast::Dart).map(|found| found.0);
            note(
                "a stone at 800 pixels a frame does not pass through a plank",
                stone == Some(Vec2::new(150.0, HIGH_PLANKS + STONE_HALF.y)),
            );
            note(
                "a dart at 600 pixels a frame does not pass through a post one tile thick",
                dart == Some(Vec2::new(POST - DART.x, GROUND + HERO.y)),
            );
        }
        at::ON_PLANK => {
            note(
                "a plank is passed from below and stood on from above",
                standing(LOW_PLANK)
                    && story.peak > LOW_PLANK + HERO.y + 8.0
                    && story.bumps[1] == 0
                    && jumps == 1
                    && landings == 1,
            );
            story.peak = place.y;
        }
        at::TAPPED => {
            story.tap = story.peak - place.y;
            story.peak = place.y;
        }
        at::HELD => {
            let (tap, held) = (story.tap, story.peak - place.y);
            note(
                "a jump is as high as the button is held: a tap is less than half",
                standing(LOW_PLANK)
                    && (held - 77.0).abs() < 6.0
                    && tap > 4.0
                    && tap < 0.5 * held
                    && jumps == 3
                    && landings == 3,
            );
        }
        at::DROPPED => note(
            "with down and the button it drops through the plank to the ground",
            standing(GROUND) && jumps == 3 && landings == 4,
        ),
        at::COYOTE_PRESS => note(
            "it has walked off the edge of the pit and is falling",
            !contact.floor && place.x - HERO.x > PIT && place.y < GROUND + HERO.y && jumps == 3,
        ),
        at::COYOTE_RISING => note(
            "a jump pressed four frames after the edge is still made (coyote time)",
            !contact.floor && body.velocity.y > 300.0 && jumps == 4,
        ),
        at::ACROSS => note(
            "and carries it over the pit",
            standing(GROUND) && place.x > PIT + 2.0 * TILE + HERO.x && landings == 5,
        ),
        at::BUFFER_PRESS => note(
            "in the air again, coming down, the button is pressed before it lands",
            !contact.floor && body.velocity.y < 0.0 && jumps == 5 && landings == 5,
        ),
        at::BUFFERED => note(
            "and the jump is made when it lands (buffered)",
            standing(GROUND) && jumps == 6 && landings == 7,
        ),
        at::CLIMBING => note(
            "on the ladder it climbs at its climbing speed and gravity does not pull",
            contact.climbing
                && !contact.floor
                && body.velocity.y == 90.0
                && place.y > GROUND + 2.0 * TILE,
        ),
        at::TOP => note(
            "it stands on the ladder's top, which was no jump and no landing",
            standing(HIGH_PLANKS) && !contact.climbing && jumps == 6 && landings == 7,
        ),
        at::POST => note(
            "off the planks' end it lands hard on the ground and is stopped by the post",
            standing(GROUND)
                && contact.right
                && place.x == POST - HERO.x
                && landings == 8
                && story.hardest[0] > 500.0
                && story.bumps[3] == 1,
        ),
        _ => {}
    }
    story.results = results;
    if frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: hero {:?}, jumps {:?}, landings {:?} (hardest {:?}), bumps {:?}, enemy {:?} \
         turns {}+{}, bug {:?} turns {}, changes {:?}, delta {} ms, work {} us",
        stats.frame,
        place,
        story.jumped,
        story.landed,
        story.hardest,
        story.bumps,
        enemy.0,
        story.wall_turns,
        story.ledge_turns,
        bug.0,
        story.bug_turns,
        story.changes,
        time.delta().as_millis(),
        stats.work_micros
    );
    for &(name, ok) in &story.results {
        t.check(name, ok);
    }
    t.check("every part was checked", story.results.len() == 14);
    t.check(
        "the enemy, by the same component, turned at the post and at the pit's edge",
        story.wall_turns >= 1 && story.ledge_turns >= 1,
    );
    t.check(
        "and never left its floor or jumped",
        story.enemy_low == 0.0_f32.min(GROUND + ENEMY.y)
            && enemy.0.y == GROUND + ENEMY.y
            && enemy.0.x >= LEFT_POST + ENEMY.x
            && enemy.0.x < PIT
            && story.jumped[1] == 0
            && story.landed[1] == 0,
    );
    t.check(
        "the crate fell, landed once and lies still",
        find(Cast::Crate).is_some_and(|(at, body, contact)| {
            at == Vec2::new(216.0, GROUND + CRATE.y) && body.velocity == Vec2::ZERO && contact.floor
        }) && story.landed[2] == 1
            && story.hardest[2] > 500.0,
    );
    t.check(
        "what was stopped in its first frame is not news, and without gravity nothing lands",
        story.landed[3] == 0 && story.landed[4] == 0 && story.landed[5] == 0,
    );
    t.check(
        "seen from above, the bug moves both ways with no gravity, round its room",
        story.bug_turns >= 8 && bug.1.velocity.length() > 79.0 && bug.1.is_top_down(),
    );
    t.check(
        "and is stopped by each of the four walls, exactly at them",
        story.bug_low == BUG_LOW && story.bug_high == BUG_HIGH,
    );
    t.check(
        "a contact changes when something begins, not every frame",
        story.changes[0] > 10
            && story.changes[0] < 60
            && story.changes[1] < 20
            && story.changes[2] <= 3,
    );
    t.check("something was drawn", stats.tiles > 60 && stats.quads >= 6);
    t.report(); // the test runner stops here; the controller is yours from now on
}
