//! Mixes: the three ways something can be mixed with what is behind it ([`Blend`]).
//!
//! - **Over**, the usual: it covers what is behind it, by its alpha.
//! - **Add**: it is added to what is behind it. Light on light: glows, fire, sparks.
//! - **Subtract**: it is taken away from what is behind it. Dark smoke, shade.
//!
//! The top of the screen is 2D: two strips of a known colour with rectangles and
//! sprites on them in each mode. The sprite's picture has four bands: orange and solid,
//! orange and half see-through, white, and nothing at all.
//!
//! Below is 3D: a brown wall with a row of panels in front of it (a glow, a fainter
//! glow, a patch of shade, a glow with a texture, a pane of ordinary glass), a green
//! block in front of the first glow, a glow behind the wall that must not show, two
//! glows on the right that cross each other, and a glowing strip of floor that runs
//! past the camera (which the CPU has to cut at the edge of the view).
//!
//! Ten frames in, pixels of all of these are read back and compared with what the
//! graphics chip's blend formula gives. On a PC and the web that formula is the
//! software model's, taken from the chip's public documentation: it has NOT been
//! measured on a console yet (see `docs/effects.md`).
#![no_std]
extern crate alloc;
use alloc::vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AlphaMode, Blend, Camera3d, ClearColor, Color, Display, FrameStats, Mesh, Mesh3d, MeshId,
    Meshes, Ps2Plugin, Quad, Sprite, Text,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::float::{cos, sin};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(20, 30, 50);
/// The two strips the 2D things lie on: a dark one and a bright one.
const DARK: Color = Color(40, 60, 80);
const BRIGHT: Color = Color(200, 180, 90);
/// Rectangles.
const WARM: Color = Color(100, 50, 25);
const PALE: Color = Color(60, 70, 90);
const INK: Color = Color(30, 70, 20);
const SOLID: Color = Color(250, 240, 10);
/// The sprite's picture: an orange band, and its alpha when half see-through.
const ORANGE: Color = Color(200, 100, 50);
const HALF: u8 = 0x40;
/// The 3D part.
const WALL: Color = Color(60, 40, 20);
const GLOW: Color = Color(100, 80, 200);
const SHADE: Color = Color(30, 10, 50);
const GLASS: Color = Color(220, 220, 255);
const BLOCK: Color = Color(10, 200, 10);
const RED: Color = Color(50, 0, 0);
const BLUE: Color = Color(0, 20, 90);
const FLOOR: Color = Color(40, 90, 30);

/// The camera: at this distance in front of the wall, looking straight at it.
const EYE: f32 = 8.0;
const FOV: f32 = 50.0;

/// The frames the checks look at; the picture must be the same at both.
const FIRST_LOOK: u32 = 10;
const SECOND_LOOK: u32 = 12;
/// Checksum of the test picture at 640x512 AS THE SOFTWARE MODEL DRAWS IT. Not a
/// console's: the model's arithmetic for adding and taking away is from documentation
/// and has not been measured on a console yet.
const MODEL_CRC32: u32 = 0xc284_9311;

#[derive(Resource, Default)]
struct Story {
    checks: Checks,
    crc: u32,
}

fn main() {
    println!("mixes");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}

/// A flat panel facing the camera, `width` by `height`, with a texture point per corner.
fn panel(width: f32, height: f32) -> Mesh {
    let (x, y) = (width / 2.0, height / 2.0);
    Mesh::new(
        vec![
            Vec3::new(-x, -y, 0.0),
            Vec3::new(x, -y, 0.0),
            Vec3::new(x, y, 0.0),
            Vec3::new(-x, y, 0.0),
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    )
    .with_uvs(vec![
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
    ])
}

/// A mesh shown in exactly its own colour: no light on it.
fn unlit(mesh: MeshId, color: Color) -> Mesh3d {
    let mut part = Mesh3d::new(mesh, color);
    part.unlit = true;
    part
}

/// Where the things of the 3D part are (the checks look at the same places).
const GLOW_AT: Vec3 = Vec3::new(-3.4, -0.5, 1.0);
const FAINT_AT: Vec3 = Vec3::new(-2.5, -0.5, 1.0);
const SHADE_AT: Vec3 = Vec3::new(-1.6, -0.5, 1.0);
const PICTURE_AT: Vec3 = Vec3::new(-0.7, -0.5, 1.0);
const GLASS_AT: Vec3 = Vec3::new(0.1, -0.5, 1.0);
const BLOCK_AT: Vec3 = Vec3::new(-2.914, -0.4286, 2.0);
const HIDDEN_AT: Vec3 = Vec3::new(-4.2, 0.25, -1.0);
const FLAT_AT: Vec3 = Vec3::new(2.0, -0.5, 1.0);
const TILTED_AT: Vec3 = Vec3::new(3.5, -0.5, 1.2);
/// The strip of floor: its height, its middle from side to side, and how far it runs
/// (past the camera, which is at `EYE`).
const STRIP_Y: f32 = -1.2;
const STRIP_X: f32 = 1.0;
const STRIP_Z: (f32, f32) = (2.0, 9.0);

/// The sprite's picture, 8 by 8: four bands of two columns each.
fn bands() -> [u32; 64] {
    let orange = ORANGE.pixel() & 0xFF_FFFF;
    let band = [
        orange | 0x80 << 24,
        orange | (HALF as u32) << 24,
        0x80FF_FFFF,
        0x00FF_FFFF,
    ];
    core::array::from_fn(|i| band[i % 8 / 2])
}

fn setup(mut commands: Commands, mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let half_h = display.screen.height as f32 / 2.0;
    let picture = display.load_texture(8, 8, &bands());

    // --- 2D: two strips, with rectangles and sprites on them.
    let rows = [(half_h - 44.0, DARK), (half_h - 110.0, BRIGHT)];
    for (y, color) in rows {
        commands.spawn((
            Quad {
                size: Vec2::new(600.0, 56.0),
                color,
            },
            Transform::from_xyz(0.0, y, 0.0),
        ));
        let square = |color: Color| Quad {
            size: Vec2::splat(40.0),
            color,
        };
        // A rectangle added, two added on top of each other, one taken away, and one
        // that says `Blend::Over`, which is a plain solid rectangle.
        commands.spawn((
            square(WARM),
            Blend::Add,
            Transform::from_xyz(-260.0, y, 1.0),
        ));
        commands.spawn((
            square(PALE),
            Blend::Add,
            Transform::from_xyz(-200.0, y, 1.0),
        ));
        commands.spawn((
            square(PALE),
            Blend::Add,
            Transform::from_xyz(-200.0, y, 1.1),
        ));
        commands.spawn((
            square(INK),
            Blend::Subtract,
            Transform::from_xyz(-140.0, y, 1.0),
        ));
        commands.spawn((
            square(SOLID),
            Blend::Over,
            Transform::from_xyz(-80.0, y, 1.0),
        ));
        // The sprite: as always, added, taken away, added at half strength; and then a
        // plain one again, drawn after all of those.
        let sprite = Sprite::new(picture, Vec2::new(64.0, 32.0));
        let faint = Sprite {
            opacity: 128,
            ..sprite
        };
        commands.spawn((sprite, Blend::Over, Transform::from_xyz(-10.0, y, 1.0)));
        commands.spawn((sprite, Blend::Add, Transform::from_xyz(60.0, y, 1.0)));
        commands.spawn((sprite, Blend::Subtract, Transform::from_xyz(130.0, y, 1.0)));
        commands.spawn((faint, Blend::Add, Transform::from_xyz(200.0, y, 1.0)));
        commands.spawn((sprite, Transform::from_xyz(268.0, y, 2.0)));
    }
    // A plain sprite under all of the above: the first see-through thing drawn after
    // the 3D part, whose last mesh is a glow.
    commands.spawn((
        Sprite::new(picture, Vec2::new(64.0, 32.0)),
        Transform::from_xyz(-120.0, -half_h + 30.0, 0.5),
    ));
    commands.spawn((
        Text::new("MIXES", 2, Color(255, 255, 255)),
        Transform::from_xyz(-250.0, -half_h + 30.0, 3.0),
    ));

    // --- 3D.
    commands.spawn((
        Camera3d {
            fov_degrees: FOV,
            near: 1.0,
            far: 30.0,
        },
        Transform::from_xyz(0.0, 0.0, EYE),
    ));
    let wall = meshes.add(panel(5.0, 2.0));
    commands.spawn((unlit(wall, WALL), Transform::from_xyz(-2.0, -0.5, 0.0)));
    // In front of the wall: a glow, a fainter one, a patch of shade, a glow with the
    // sprite's picture on it, and a pane of ordinary glass.
    let tile = meshes.add(panel(0.8, 1.0));
    commands.spawn((
        unlit(tile, GLOW),
        Blend::Add,
        Transform::from_translation(GLOW_AT),
    ));
    let mut faint = unlit(tile, GLOW);
    faint.opacity = 128;
    commands.spawn((faint, Blend::Add, Transform::from_translation(FAINT_AT)));
    commands.spawn((
        unlit(tile, SHADE),
        Blend::Subtract,
        Transform::from_translation(SHADE_AT),
    ));
    commands.spawn((
        unlit(tile, Color(255, 255, 255)).textured(picture),
        Blend::Add,
        Transform::from_translation(PICTURE_AT),
    ));
    let mut glass = unlit(tile, GLASS);
    glass.alpha_mode = AlphaMode::Blend;
    glass.opacity = 128;
    commands.spawn((glass, Transform::from_translation(GLASS_AT)));
    // A solid block in front of the first glow hides it; a glow behind the wall is hidden.
    let small = meshes.add(panel(0.3, 0.3));
    commands.spawn((unlit(small, BLOCK), Transform::from_translation(BLOCK_AT)));
    commands.spawn((
        unlit(small, GLOW),
        Blend::Add,
        Transform::from_translation(HIDDEN_AT),
    ));
    // Two glows that cross: the tilted one's middle is farther from the camera, so it
    // is drawn first, but its left end is in front of the flat one. Both must show
    // there: a glow leaves the depth buffer alone.
    let flat = meshes.add(panel(1.0, 1.0));
    commands.spawn((
        unlit(flat, RED),
        Blend::Add,
        Transform::from_translation(FLAT_AT),
    ));
    let wide = meshes.add(panel(4.0, 1.0));
    commands.spawn((
        unlit(wide, BLUE),
        Blend::Add,
        Transform::from_translation(TILTED_AT).with_rotation(Quat::from_rotation_y(0.349)),
    ));
    // A glowing strip of floor that runs past the camera.
    let (near, far) = (STRIP_Z.1, STRIP_Z.0);
    let strip = meshes.add(Mesh::new(
        vec![
            Vec3::new(STRIP_X - 0.4, STRIP_Y, near),
            Vec3::new(STRIP_X + 0.4, STRIP_Y, near),
            Vec3::new(STRIP_X + 0.4, STRIP_Y, far),
            Vec3::new(STRIP_X - 0.4, STRIP_Y, far),
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    ));
    commands.spawn((unlit(strip, FLOOR), Blend::Add, Transform::default()));
}

type Rgb = (i32, i32, i32);

fn rgb(color: Color) -> Rgb {
    (color.0 as i32, color.1 as i32, color.2 as i32)
}

/// What the graphics chip's blend formula gives for one pixel: `source` with `alpha`
/// (128 is 1.0) mixed with `under`. Per channel, with the product shifted down by 7
/// bits (rounding down) and the result kept within 0..=255:
///
/// ```text
/// Over:      (source - under) * alpha / 128 + under
/// Add:        source          * alpha / 128 + under
/// Subtract:  -source          * alpha / 128 + under
/// ```
fn mixed(blend: Blend, source: Rgb, alpha: i32, under: Rgb) -> Rgb {
    let channel = |s: i32, d: i32| {
        let product = match blend {
            Blend::Over => s - d,
            Blend::Add => s,
            Blend::Subtract => -s,
        } * alpha;
        ((product >> 7) + d).clamp(0, 255)
    };
    (
        channel(source.0, under.0),
        channel(source.1, under.1),
        channel(source.2, under.2),
    )
}

fn checks(
    display: Res<Display>,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    blends: Query<&Blend>,
) {
    if stats.frame != FIRST_LOOK && stats.frame != SECOND_LOOK {
        return;
    }
    let screen = &display.screen;
    let snap = Snapshot::take(screen);
    let crc = snap.crc32();
    let mut t = core::mem::take(&mut story.checks);
    if stats.frame == SECOND_LOOK {
        t.check(
            "the next frames are the same picture: nothing is left switched over",
            crc == story.crc,
        );
        t.report(); // the test runner stops here; the picture stays on screen
        return;
    }
    story.crc = crc;
    println!(
        "frame {}: {} quads, {} sprites, {} triangles, work {} us (3D {} us), vu1 {}",
        stats.frame,
        stats.quads,
        stats.sprites,
        stats.triangles,
        stats.work_micros,
        stats.draw_3d_micros,
        display.uses_vu1()
    );
    println!("  {:?}", stats.profile);
    let look = |at: (u32, u32)| {
        let pixel = snap.pixel(at.0, at.1);
        (
            (pixel & 0xFF) as i32,
            (pixel >> 8 & 0xFF) as i32,
            (pixel >> 16 & 0xFF) as i32,
        )
    };
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    t.check(
        "everything is there",
        stats.quads == 12 && stats.sprites == 11 && blends.iter().len() == 26,
    );

    // --- 2D. Where a thing at (x, y) of the 2D world is on screen.
    let flat = |x: f32, y: f32| ((half_w + x) as u32, (half_h - y) as u32);
    for (name, y, strip) in [
        ("dark", half_h - 44.0, rgb(DARK)),
        ("bright", half_h - 110.0, rgb(BRIGHT)),
    ] {
        println!("  on the {name} strip:");
        let mut same = |what: &str, got: Rgb, want: Rgb| {
            if got != want {
                println!("    {what}: {got:?}, expected {want:?}");
            }
            t.check(what, got == want);
        };
        same(
            "a rectangle is added to the strip",
            look(flat(-260.0, y)),
            mixed(Blend::Add, rgb(WARM), 128, strip),
        );
        let once = mixed(Blend::Add, rgb(PALE), 128, strip);
        same(
            "two rectangles are added one after the other",
            look(flat(-200.0, y)),
            mixed(Blend::Add, rgb(PALE), 128, once),
        );
        same(
            "a rectangle is taken away from the strip",
            look(flat(-140.0, y)),
            mixed(Blend::Subtract, rgb(INK), 128, strip),
        );
        same(
            "a rectangle with Blend::Over is solid",
            look(flat(-80.0, y)),
            rgb(SOLID),
        );
        same(
            "the strip itself is untouched between them",
            look(flat(-170.0, y)),
            strip,
        );
        // The sprite's four bands, 16 pixels each: (colour, alpha).
        let bands = [
            (rgb(ORANGE), 0x80),
            (rgb(ORANGE), HALF as i32),
            ((255, 255, 255), 0x80),
            ((255, 255, 255), 0),
        ];
        let mut sprite = |what: &str, x: f32, blend: Blend, strength: i32| {
            let want =
                bands.map(|(color, alpha)| mixed(blend, color, (alpha * strength) >> 7, strip));
            let got = [0, 1, 2, 3].map(|band| look(flat(x - 24.0 + 16.0 * band as f32, y)));
            if got != want {
                println!("    {what}: {got:?}, expected {want:?}");
            }
            t.check(what, got == want);
        };
        sprite("a sprite as always", -10.0, Blend::Over, 128);
        sprite("a sprite, added", 60.0, Blend::Add, 128);
        sprite("a sprite, taken away", 130.0, Blend::Subtract, 128);
        sprite("a sprite, added at half strength", 200.0, Blend::Add, 64);
        sprite(
            "a plain sprite drawn after those is as always",
            268.0,
            Blend::Over,
            128,
        );
    }
    // The plain sprite at the bottom, over the background.
    {
        let bands = [
            (rgb(ORANGE), 0x80),
            (rgb(ORANGE), HALF as i32),
            ((255, 255, 255), 0x80),
            ((255, 255, 255), 0),
        ];
        let want = bands.map(|(color, alpha)| mixed(Blend::Over, color, alpha, rgb(BACKGROUND)));
        let got =
            [0, 1, 2, 3].map(|band| look(flat(-120.0 - 24.0 + 16.0 * band as f32, -half_h + 30.0)));
        if got != want {
            println!("    the first sprite after 3D: {got:?}, expected {want:?}");
        }
        t.check(
            "the first sprite after the 3D glows is mixed as always",
            got == want,
        );
    }
    // The two strips differ where it matters: on the bright one, adding stops at white
    // and on the dark one, taking away stops at black.
    t.check(
        "adding stops at full brightness",
        mixed(Blend::Add, rgb(WARM), 128, rgb(BRIGHT)).0 == 255
            && look(flat(-260.0, half_h - 110.0)).0 == 255,
    );
    t.check(
        "taking away stops at black",
        mixed(Blend::Subtract, rgb(INK), 128, rgb(DARK)).1 == 0
            && look(flat(-140.0, half_h - 44.0)).1 == 0,
    );

    // --- 3D. Where a point of the world is on screen, the way the renderer projects it.
    println!("  in 3D:");
    let half = FOV.to_radians() / 2.0;
    let zoom = cos(half) / sin(half);
    let on_screen = |point: Vec3| {
        let depth = EYE - point.z;
        let (x, y) = (point.x * zoom / (4.0 / 3.0) / depth, point.y * zoom / depth);
        ((half_w + x * half_w) as u32, (half_h - y * half_h) as u32)
    };
    let mut same = |what: &str, at: Vec3, want: Rgb| {
        let got = look(on_screen(at));
        if got != want {
            println!("    {what}: {got:?}, expected {want:?}");
        }
        t.check(what, got == want);
    };
    let wall = rgb(WALL);
    let aside = Vec3::new(0.3, -0.35, 0.0);
    same("the wall", Vec3::new(-2.0, 0.3, 0.0), wall);
    same(
        "a glow is added to the wall behind it",
        GLOW_AT + aside,
        mixed(Blend::Add, rgb(GLOW), 128, wall),
    );
    same(
        "a glow at half strength adds half",
        FAINT_AT,
        mixed(Blend::Add, rgb(GLOW), 64, wall),
    );
    same(
        "shade is taken away from the wall",
        SHADE_AT,
        mixed(Blend::Subtract, rgb(SHADE), 128, wall),
    );
    // The textured glow's four bands, a fifth of a metre each.
    let band = |n: f32| PICTURE_AT + Vec3::new(-0.3 + 0.2 * n, 0.0, 0.0);
    same(
        "a textured glow adds its picture",
        band(0.0),
        mixed(Blend::Add, rgb(ORANGE), 128, wall),
    );
    same(
        "less where the picture is half see-through",
        band(1.0),
        mixed(Blend::Add, rgb(ORANGE), HALF as i32, wall),
    );
    same(
        "up to white and no further",
        band(2.0),
        mixed(Blend::Add, (255, 255, 255), 128, wall),
    );
    same("and nothing where the picture is empty", band(3.0), wall);
    same(
        "ordinary glass drawn after the glows is mixed as always",
        GLASS_AT,
        mixed(Blend::Over, rgb(GLASS), 64, wall),
    );
    same(
        "a solid block in front of a glow hides it",
        BLOCK_AT,
        rgb(BLOCK),
    );
    same("a glow behind the wall does not show", HIDDEN_AT, wall);
    let sky = rgb(BACKGROUND);
    let red = mixed(Blend::Add, rgb(RED), 128, sky);
    same(
        "a glow over the background",
        FLAT_AT + Vec3::new(-0.4, 0.0, 0.0),
        red,
    );
    same(
        "two glows that cross both show: a glow does not write depth",
        FLAT_AT + Vec3::new(0.3, 0.0, 0.0),
        mixed(Blend::Add, rgb(BLUE), 128, red),
    );
    same(
        "a glow cut at the edge of the view (on the CPU) is added too",
        Vec3::new(STRIP_X, STRIP_Y, 5.0),
        mixed(Blend::Add, rgb(FLOOR), 128, sky),
    );
    if display.uses_vu1() {
        t.check(
            "the strip of floor was cut on the CPU, the rest went to the vector unit",
            stats.profile.cpu_meshes == 1 && stats.profile.vu1_meshes == 10,
        );
    }

    println!(
        "framebuffer crc32 = {crc:#010x} (the software model's picture; not confirmed on a console)"
    );
    // The model's own number, so that a PC and a browser are known to draw the same.
    // A console is not held to it until the blend arithmetic has been measured there.
    if screen.height == 512 && !cfg!(target_arch = "mips64") {
        t.check(
            "the picture is the software model's reference",
            crc == MODEL_CRC32,
        );
    }
    story.checks = t;
}
