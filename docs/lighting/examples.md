# Light: the two examples

Two programs to run and change: `dusk`, a baked level with coloured light on what moves,
shadows and a sky; and `lantern`, a point light carried through a level.

## The `dusk` example

### What it shows

A walled yard at dusk from Blender: light baked into the level's vertex colours, two
coloured suns and a sky-and-ground ambient on what moves, blob shadows on the floor under
it, and a sky. It is the example to copy from for a level with painted light.

![A walled yard at dusk: an orange sky, grey-blue paving with a warm pool of light under a lamp, a white ball on a stand that is orange on one side and blue on the other, a ramp up to a platform](../images/examples/dusk.png)
*`dusk`. Baked: the paving, the walls, the lamp and its pool of light, the orange panel
on the far wall. Lit while it runs: the white ball on the stand, the small ball that
circles the yard, the crate that hovers at the back on the right.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc dusk --run` |
| In a browser | `./x web dusk --run` |
| On a console | `./x ps2 dusk --release --run` |
| Its checks | `./x pc dusk --test`, `./x web dusk --test`, `./x ps2 dusk --release --test` |

### Controls

None: it runs by itself. The program reads no button and no stick, so neither the
controller nor the keys that stand in for it on a PC (W A S D, the mouse, Space and the
rest of [the fixed layout](../input.md#keyboard-and-mouse)) do anything. The ball circles
the yard and bounces, the crate hovers and turns, for as long as you watch. There is
nothing to take over.

### Its assets

Two files, both exported from `art/Yard.blend`
([From Blender to the PS2](../BLENDER.md) explains the collections and the exporter):

```text
art/Yard.blend                      the source
assets/levels/LVL_Yard.glb          what you see, with two suns and the camera
assets/collision/COL_Yard.glb       the floor, the platform and the ramp up to it
```

What is in the level, by object:

```text
Ground                   the paving: 512 triangles, material Paving (baked, textured)
Wall.N .S .W .E          the walls, material Stone (baked)
Platform, Ramp           material Stone (baked)
Panel                    the orange rectangle on the far wall, painted 220 / 140 / 60
Lamp.Post, Lamp.Head     the head's material is Glow (one colour)
Stand                    what the white ball rests on
Orb                      the white ball: material Plaster, a Principled BSDF, so it is lit
Sun.Key, Sun.Fill        two Sun lights
Camera                   the camera the game looks through
Start                    an empty with the property SpawnPoint
```

The collision file holds three plain meshes: `Floor`, `Platform.Col` and `Ramp.Col`, 20
triangles. The build converts both files and prints what it made: 904 triangles in the
level, one texture of 2 KB of video memory.

To change it: open `art/Yard.blend` in Blender, change it, **File → Export → Export All
Collections**, then run the example again. The build converts whatever is in `assets/`;
there is no other step ([Assets and file names](../assets.md)).

### A tour of the source

Everything is in `examples/dusk/src/lib.rs`; `src/main.rs` only calls it. In reading
order:

**1. The `App`.** What is registered, and when it runs:

From `examples/dusk/src/lib.rs`, lines 93-106:

```rust
fn main() {
    println!("dusk");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(NIGHT))
        .insert_resource(Sky::new(NIGHT, GLOW, LAND))
        // This line switches from the one white light to the level's coloured suns.
        .insert_resource(Ambient::new(SKY, GROUND))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (roll, turn))
        .add_systems(bevy_app::First, checks)
        .run();
}
```

- `Ps2Plugin` is the engine. The three resources after it are three parts of this
  chapter: the background colour and the [sky](shadows-and-sky.md#a-sky), and the
  [switch to coloured lights](../lighting.md#coloured-lights-for-what-moves).
- `Story` is the example's own resource: a step counter and what the checks remember.
- `setup` runs once at `Startup`; `roll` and `turn` run every frame in `Update`.
- `checks` runs in `First`, the first schedule of a frame. There it sees the picture of
  the frame before, complete on screen.

**2. `setup`.** It loads and spawns the level (quoted under
[In code: nothing](../lighting.md#in-code-nothing)), which brings the baked yard, the suns and the
camera. Then it spawns the two things that move, each with a `BlobShadow` (quoted under
[A shadow under a thing](shadows-and-sky.md#a-shadow-under-a-thing)), and the word "DUSK" as text.
Nothing in it mentions a light.

**3. Where the ball is.** One function says where the ball is at a step, so that the
system that moves it and the checks agree:

From `examples/dusk/src/lib.rs`, lines 144-156:

```rust
fn ball_at(step: u32, scenes: &Scenes, yard: &Yard) -> (Vec3, f32) {
    // Timed so that the two looks find it at the top of a bounce: far from the camera
    // over the paving, then over the platform.
    let since = step as f32 - FIRST_LOOK as f32;
    let angle = (-90.0 + since * (130.0 / 60.0)).to_radians();
    let (x, z) = (CIRCLE * cos(angle), CIRCLE * sin(angle));
    let floor = scenes
        .collision(yard.level)
        .and_then(|collision| collision.ground(Vec3::new(x, 10.0, z), 0.0))
        .unwrap_or(0.0);
    let hop = BOUNCE * sin((step as f32 + 10.0) * (core::f32::consts::PI / 20.0)).abs();
    (Vec3::new(x, floor + BALL + hop, z), floor)
}
```

- The ball runs on a circle of radius `CIRCLE` (4.5 m), a little over two degrees a
  step.
- `scenes.collision(yard.level)` is the level's collision, and `collision.ground(point,
  0.0)` the height of the floor under a point. This is the same question the blob
  shadow asks. The ball bounces on whatever floor is there: the paving, the ramp, the
  platform.
- `hop` is the bounce: up to `BOUNCE` (0.7 m) over the floor.

**4. The two systems that move things.** This is the part that plays by itself; no
input is read anywhere:

From `examples/dusk/src/lib.rs`, lines 158-178:

```rust
fn roll(
    mut story: ResMut<Story>,
    scenes: Res<Scenes>,
    yard: Res<Yard>,
    mut ball: Query<&mut Transform, With<Ball>>,
) {
    story.step += 1;
    story.shown = story.step;
    let (place, _) = ball_at(story.step, &scenes, &yard);
    for mut transform in &mut ball {
        transform.translation = place;
    }
}

fn turn(story: Res<Story>, mut crates: Query<&mut Transform, With<Crate>>) {
    let t = story.step as f32;
    for mut transform in &mut crates {
        transform.translation = CRATE + Vec3::Y * (0.6 * sin(t * 0.05));
        transform.rotation = Quat::from_rotation_y(t * 0.03) * Quat::from_rotation_x(t * 0.021);
    }
}
```

`roll` counts the step and puts the ball where `ball_at` says. `turn` lets the crate
rise, sink and tumble, so that every side of it passes through both suns' light. The
shadows follow by themselves: the engine reads each entity's place after `Update`.

**5. The checks.** At frames 40 and 100 the `checks` system reads the picture back and
looks at single pixels. To know *which* pixel shows a point of the world, it projects
the point the way the renderer does:

From `examples/dusk/src/lib.rs`, lines 199-217:

```rust
    // Where a point of the world is on screen, the way the renderer projects it.
    let view = eye.to_matrix().inverse();
    let half = lens.fov_degrees.to_radians() / 2.0;
    let zoom = cos(half) / sin(half);
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    let on_screen = |point: Vec3| {
        let p = view.transform_point3(point);
        let (x, y) = (p.x * zoom / (4.0 / 3.0) / -p.z, p.y * zoom / -p.z);
        ((half_w + x * half_w) as u32, (half_h - y * half_h) as u32)
    };
    let snap = Snapshot::take(screen);
    let rgb = |pixel: u32| {
        (
            (pixel & 0xFF) as i32,
            (pixel >> 8 & 0xFF) as i32,
            (pixel >> 16 & 0xFF) as i32,
        )
    };
    let look = |at: (u32, u32)| snap.pixel(at.0, at.1) & 0xFF_FFFF;
```

`Snapshot::take` copies the picture out of video memory; `look` gives one pixel of it
and `rgb` its three channels. With these, a check is one comparison. The side of the
white ball that faces a sun is the ball's middle plus the direction to that sun times
its radius:

From `examples/dusk/src/lib.rs`, lines 272-279:

```rust
        // The white ball on the stand: the side towards each sun takes that sun's colour.
        let warm = rgb(look(on_screen(ORB + to_key * ORB_RADIUS)));
        let cool = rgb(look(on_screen(ORB + to_fill * ORB_RADIUS)));
        println!("  the white ball: towards the warm sun {warm:?}, towards the cool sun {cool:?}");
        t.check(
            "a white ball is orange on the side of the warm sun",
            warm.0 > 230 && warm.0 > warm.1 + 30 && warm.1 > warm.2 + 15,
        );
```

The shadow checks compare the two looks. At the first look the ball is over the paving,
and the program remembers the colour of the paving under it and of the platform where
the ball will be 60 frames later. At the second look the ball is over the platform: the
paving must have become lighter again, and the platform darker.

### What it checks

23 checks in a run on a PC (`./x pc dusk --test`); the program prints each with `ok` or
`FAIL`:

- the yard is drawn
- the level's collision came with it
- the level's two suns arrived
- one sun is warm and one is cool
- the warm sun has Blender's colour and full strength
- the cool sun is blue and weaker
- a white ball is orange on the side of the warm sun
- and blue on the side of the cool sun
- the top of the ball is lit by the sky
- a painted colour arrives unchanged
- the lamp's pool of light is painted on the paving
- far from the lamp the paving is dusk blue
- the sky glows at the horizon
- and turns to night above it
- a row of sky is one colour from side to side
- two things have a shadow
- the ball is over the paving
- the ball's way leads over the platform
- the ball is over the platform
- the ball's shadow darkened the paving under it
- the shadow lies on the platform when the ball is over it
- a shadow keeps its colour's balance: it only darkens
- paving that nothing passes over is the same picture both times

The source has 24 `.check(` calls: some run more than once, or only on some platforms.

What each group proves:

- **The first two**: the level and its collision were loaded, so everything after them
  looks at a real picture.
- **The four about the suns**: Sun lights placed in Blender arrive as `Sun` entities
  with Blender's colour and strength, without a line of code.
- **The three about the white ball**: coloured lighting is on, each sun colours the
  side that faces it, and the ambient's sky colour reaches the top.
- **The three about painted colours**: baked light arrives exactly. The panel reads
  back as 220, 140, 60 to within one step, whatever the suns do.
- **The three about the sky**: the horizon's colour is on the horizon's row, the colour
  changes towards the top, and a row is one colour from side to side.
- **The shadow checks**: two entities have a shadow; the shadow darkens the floor under
  the ball, moves with it, climbs onto the platform, only darkens (it does not tint),
  and leaves the rest of the picture alone.

### Ideas to change

Each is one edit to `examples/dusk/src/lib.rs`. `git checkout examples/dusk` puts the
file back.

| Change | What happens |
|---|---|
| `const CIRCLE: f32 = 4.5;` to `2.0` | The ball circles near the middle and never reaches the platform. 2 checks fail: "the ball's way leads over the platform" and "the ball is over the platform"; 21 pass |
| `const BOUNCE: f32 = 0.7;` to `3.0` | The ball bounces three metres high, and its shadow nearly fades away at the top of each bounce. 2 checks fail: "the ball's shadow darkened the paving under it" and "the shadow lies on the platform when the ball is over it" |
| The crate's `Color(235, 235, 235)` to `Color(255, 0, 0)` | A red crate shows only the red part of each light: it is bright towards the orange sun and dim towards the blue one. All 23 checks still pass |
| Take `.smooth()` off the ball's `Mesh3d` | The ball is shaded face by face, like a cut gem. All 23 checks still pass |
| `BlobShadow::new(0.6)` to `BlobShadow { darkness: 255, ..BlobShadow::new(0.6) }` | The ball's shadow is black in the middle instead of grey. All 23 checks still pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 137 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/collision/COL_Yard.glb` |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 413 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 96 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 110; `SceneId` at line 64 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Yard.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Yard.glb` |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.collision` at `src/lib.rs` line 151 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 184 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Yard.glb` |
| [Baked light](../lighting.md#baked-light) | `"emissiveFactor"` in `assets/levels/LVL_Yard.glb` |
| [Coloured lights for what moves](../lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 100; `Sun` at line 189 |
| [Blob shadows](shadows-and-sky.md#blob-shadows) | `BlobShadow` at `src/lib.rs` line 125 |
| [A sky](shadows-and-sky.md#a-sky) | `Sky` at `src/lib.rs` line 98 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 124; `Camera3d` at line 188 |
| [Materials](../models/materials.md) | `.smooth` at `src/lib.rs` line 124 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 80 |
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`BlobShadow`](../reference.md#blobshadow), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Sky`](../reference.md#sky), [`Sun`](../reference.md#sun),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.

### Console status

Passed on a real PlayStation 2: 4.5 ms a frame for its 1108 triangles. The painted
colours read back exactly, and the sky, the walls, the lit balls and the shadow on the
platform are the same picture, pixel for pixel, as on a PC. The textured paving differs
by one or two steps of colour, so the checksum of the whole picture differs between a
PC and a console.

### Files

`examples/dusk/src/lib.rs`; `assets/` holds the yard and its collision; `art/Yard.blend`
is the source.

### See also

[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## The `lantern` example

### What it shows

A night walk made in code: a picture as the sky that slides as the camera turns, a shadow
that is cut off at a ledge and goes down stairs in pieces, and a lantern that lights the
crate beside it. It is the example to copy from for a point light, a fitted shadow and a
sky picture, and for a baked level without Blender.

![A grey floor at night under a starry sky with purple hills: a platform on the left, three stairs in the middle with a white ball on them, two crates, and a small yellow ball](../images/examples/lantern.png)
*`lantern` after its checks: the ball walks the stairs, the lantern circles a crate and
the camera sways, so the hills slide.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc lantern --run` |
| In a browser | `./x web lantern --run` |
| On a console | `./x ps2 lantern --release --run` |
| Its checks | `./x pc lantern --test`, `./x web lantern --test`, `./x ps2 lantern --release --test` |

### Controls

None: it runs by itself. The program reads no button and no stick, so neither the
controller nor the keys that stand in for it on a PC
([the fixed layout](../input.md#keyboard-and-mouse)) do anything. For the first two
seconds (100 frames) the camera and the ball jump from pose to pose: those are the five
moments its checks look at. After that the ball walks down the stairs and back, the
lantern circles its crate and the camera sways. In the PC's window and on the web page
the show is the same and the checks do not look; F1 starts it again with the checks.

### Its assets

None: everything is made in code. The level is five boxes from the function `block`
(a floor, a platform, three stairs), the ball and the flame are `Mesh::sphere`, the
crates `Mesh::cube`, and the sky picture is 256x64 numbers from the function `texel`,
handed to `display.load_image`. To change any of it, change `setup`.

### A tour of the source

Everything is in `examples/lantern/src/lib.rs`; `src/main.rs` only calls it. In reading
order:

**1. The `App`.**

From `examples/lantern/src/lib.rs`, lines 124-142:

```rust
fn main() {
    println!("lantern");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(LAND))
        .insert_resource(Sky::new(NIGHT, GLOW, LAND))
        // Coloured lights: a point light is one of them.
        .insert_resource(Ambient::new(Color(36, 44, 84), Color(28, 24, 20)))
        // A fixed clock, one PAL frame a frame: the script below counts frames, and
        // anything that reads `Time` sees the same on every platform.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, script)
        .add_systems(First, checks)
        .run();
}
```

- `Sky` and `Ambient` as in `dusk`. The `ClearColor` is the sky's `below` colour, so
  the land past the floor's edge has one colour.
- `TimeUpdateStrategy::ManualDuration(20 ms)` makes the clock move by exactly one
  fiftieth of a second a frame. The script counts frames from that clock, so every run
  on every platform shows the same thing at the same frame.
- `setup` at `Startup`, `script` every frame in `Update`, `checks` in `First`.

**2. The sky picture's texels.** `texel(u, v)` gives the colour of one texel: hills in
sixteen shades, a red tower in the middle, stars, and 0 (clear) between them:

From `examples/lantern/src/lib.rs`, lines 148-171:

```rust
fn texel(u: u32, v: u32) -> u32 {
    let solid = |r: u32, g: u32, b: u32| 0x8000_0000 | b << 16 | g << 8 | r;
    // A zigzag between 0 and `height` that repeats every `period` texels.
    let zigzag = |u: u32, period: u32, height: u32| {
        let along = u % period;
        along.min(period - along) * height * 2 / period
    };
    let ridge = 26 + zigzag(u, 128, 12) + zigzag(u + 11, 32, 5);
    // ...
    if (u * 7919 + v * 104_729 + u * v * 31) % 97 == 0 {
        return solid(230, 230, 255);
    }
    0
}
```

A texel is `0xAABBGGRR`; alpha `0x80` is solid and 0 is clear. Because the zigzags
repeat every 128 and 32 texels, the left and right edges of the 256 texels fit
together. The checks call the same function to know which colour must be under a pixel.

**3. `setup`.** In this order: the sky picture (quoted under
[A picture as the sky](shadows-and-sky.md#a-picture-as-the-sky)); the level, five calls of `block`
(quoted under [A baked mesh made in code](../lighting.md#a-baked-mesh-made-in-code)), which also
collect each box's top for the collision; the collision handed to `Scenes`, so that
the shadow finds its ground; one `Sun` as moonlight
([A sun in code](../lighting.md#a-sun-in-code)); the ball with its fitted shadow
([A shadow that follows the ground](shadows-and-sky.md#a-shadow-that-follows-the-ground)); two crates,
plain lit cubes; the lantern ([A lantern](../lighting.md#a-lantern)); the camera and the text.

**4. The script: the part that plays by itself.** Three functions say where the
camera, the ball and the lantern are at a step. Each is a list of "up to this step":

From `examples/lantern/src/lib.rs`, lines 336-365:

```rust
fn ball_at(step: u32) -> Vec3 {
    match step {
        // Parked on the open floor.
        0..=LOOK_PARKED => Vec3::new(0.0, 0.0, 2.5),
        // On the platform, just before its ledge.
        ..=LOOK_LEDGE => Vec3::new(LEDGE - FROM_EDGE, PLATFORM_TOP, -2.0),
        // On the top tread, just before the first step down.
        ..=LOOK_STAIRS => Vec3::new(STAIRS_MIDDLE, TOP_TREAD, TOP_TREAD_END - FROM_EDGE),
        // Afterwards: down the stairs and back, for as long as anyone watches.
        _ => {
            let along = 0.5 - 0.5 * cos((step - LOOK_STAIRS) as f32 * 0.025);
            let z = TOP_TREAD_END - FROM_EDGE + along * 3.2;
            let down = bevy_math::ops::floor((z - TOP_TREAD_END) / TREAD + 1.0).clamp(0.0, 3.0);
            Vec3::new(STAIRS_MIDDLE, TOP_TREAD - down * RISER, z)
        }
    }
}

/// Where the lantern is at a step.
fn lantern_at(step: u32) -> Vec3 {
    match step {
        0..=LOOK_PARKED => LANTERN_AWAY,
        ..=LOOK_STAIRS => LANTERN_BY_CRATE,
        // Afterwards it circles its crate.
        _ => {
            let angle = 2.4 + (step - LOOK_STAIRS) as f32 * 0.03;
            NEAR_CRATE + Vec3::new(1.63 * cos(angle), 0.6, 1.63 * sin(angle))
        }
    }
}
```

The system `script` turns the clock into a step and moves the three entities:

From `examples/lantern/src/lib.rs`, lines 377-391:

```rust
    // The clock moves 20 ms a frame: this counts frames.
    story.step = (time.elapsed_secs() * 50.0 + 0.5) as u32;
    let step = story.step;
    for mut eye in &mut eye {
        // Turned to the right about the world's up, then tipped down.
        *eye = Transform::from_translation(EYE).with_rotation(
            Quat::from_rotation_y(-yaw_at(step)) * Quat::from_rotation_x(-LOOK_DOWN.to_radians()),
        );
    }
    for mut ball in &mut ball {
        ball.translation = ball_at(step) + Vec3::Y * HOVER;
    }
    for mut lantern in &mut lantern {
        lantern.translation = lantern_at(step);
    }
```

Nothing here touches a light, a shadow or the sky. The camera turns and the sky picture
slides; the ball moves and its shadow is fitted to the new ground; the lantern moves
and the crates' light changes. The engine does all three from the entities' places.

**5. The checks.** They only look when the game plays by itself, and at five steps:

From `examples/lantern/src/lib.rs`, lines 418-432:

```rust
    if !bevy_ps2::self_play() {
        return;
    }
    let step = story.step;
    let looks = [
        LOOK_TURNED,
        LOOK_ROUND,
        LOOK_PARKED,
        LOOK_LEDGE,
        LOOK_STAIRS,
    ];
    if !looks.contains(&step) || *looked == step {
        return;
    }
    *looked = step;
```

At steps 20 and 40 the camera is turned and the sky is only noted. At step 60 (camera
straight, ball parked, lantern far away) the sky picture is checked and the whole
picture is kept. Steps 80 and 100 are compared with that kept picture: a pixel that
became much darker has a shadow on it, one that became warmer is lit by the lantern,
and one that is exactly as it was has neither. A shadow check is then as short as this:

From `examples/lantern/src/lib.rs`, lines 610-617:

```rust
        t.check(
            "nothing of it hangs in the air past the ledge",
            look(air) == before(air),
        );
        t.check(
            "and the floor far below gets none",
            look(below) == before(below),
        );
```

### What it checks

24 checks (`./x pc lantern --test`); the program prints each with `ok` or `FAIL`:

- the level is drawn
- a 256x64 picture with a palette takes 17 KB of video memory
- the samples cover hills and clear sky
- every solid texel is on screen exactly, two pixels to a texel
- the middle of the picture is in the middle of the screen
- between the stars the sky's own colours show through
- above the strip there is only the sky
- turning the camera slides the picture by whole pixels
- and that is a different part of the picture
- a fifth of a turn on, the picture has come round
- the ball is over the platform
- its shadow lies on the platform
- nothing of it hangs in the air past the ledge
- and the floor far below gets none
- the lantern brightens the crate near it
- with its own warm colour
- the crate out of its range is as it was
- a side that faces the lantern less gets less of it
- the baked floor beside the lantern takes no light from it
- the ball is on the top tread
- its shadow lies on the top tread
- and on the next tread down, as a piece of its own
- the tread beyond its rim is as it was
- the platform is as it was now that the ball has left it

What each group proves:

- **The nine about the picture** (after "the level is drawn"): the picture costs the
  video memory the table says; every texel is on screen in exactly its colour and two
  pixels wide and high; clear texels show the `Sky`; a turn of the camera by 100
  pixels' worth moves the picture by exactly 100 pixels; and after a fifth of a turn
  the same picture is back.
- **The four at the ledge**: a fitted shadow lies on the platform, is cut off at its
  edge, and the floor 2.3 m below, out of `reach`, gets none.
- **The five about the lantern**: a point light brightens the mesh near it, in its own
  colour, more on the side that faces it; a mesh out of range is exactly as it was; a
  baked mesh takes nothing.
- **The five on the stairs**: the shadow lies on two treads in two pieces, does not
  reach the third, and is gone from where the ball was before.

### Ideas to change

Each is one edit to `examples/lantern/src/lib.rs`. `git checkout examples/lantern` puts
the file back.

| Change | What happens |
|---|---|
| `const REPEATS: u32 = 5;` to `2` | The hills come round twice in a full turn instead of five times: the sky slides more slowly than the world when the camera sways. All 24 checks still pass, because the script and the checks use the same constant |
| The sun's `brightness: 0.5,` to `2.0` | Strong moonlight: the ball and the tops of the crates are much brighter and bluer. The baked level does not change. All 24 checks still pass |
| The floor's `Color(120, 130, 150),` to `Color(200, 60, 60),` | A red floor with darker red sides: baked colours are shown as written. All 24 checks still pass |
| `const LANTERN_RANGE: f32 = 4.0;` to `8.0` | The near crate is brighter, and the far crate, 5.1 m from the lantern, now gets some light too. 1 check fails: "the crate out of its range is as it was" |
| The shadow's `darkness: 255,` to `150` | The ball's shadow is grey instead of black. All 24 checks still pass |
| The sun's `looking_to(Vec3::new(-0.3, -1.0, -0.4), Vec3::Y)` to `looking_to(Vec3::new(0.0, 1.0, 0.0), Vec3::Z)` | Moonlight from below: the tops of the ball and the crates go dark. All 24 checks still pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 318 |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 698 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 127 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 218; `SceneId` at line 113 |
| [World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 439; `View` at line 413 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 270; `.collision` at line 572 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 412 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 418 |
| [Baked light](../lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 198 |
| [Coloured lights for what moves](../lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 131; `Sun` at line 274 |
| [Point lights](../lighting.md#point-lights) | `PointLight` at `src/lib.rs` line 305 |
| [Blob shadows](shadows-and-sky.md#blob-shadows) | `BlobShadow` at `src/lib.rs` line 285 |
| [A sky](shadows-and-sky.md#a-sky) | `Sky` at `src/lib.rs` line 129; `SkyPicture` at line 232 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 197; `Camera3d` at line 312 |
| [Materials](../models/materials.md) | `.smooth` at `src/lib.rs` line 283; `.unlit` at line 198 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 121 |
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`BlobShadow`](../reference.md#blobshadow), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Image`](../reference.md#image),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`PointLight`](../reference.md#pointlight),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Sky`](../reference.md#sky),
  [`SkyPicture`](../reference.md#skypicture), [`Sun`](../reference.md#sun),
  [`Text`](../reference.md#text), [`View`](../reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.

### Console status

Passed on a console on 27 December 2026: 24 of 24 checks. The frame took 3.1 to 3.3 ms of work.

### Files

`examples/lantern/src/lib.rs`.

### See also

[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## Checking the light

A lit game can check its light like anything else ([Testing a game](../testing.md)): read
the picture back and compare pixels. Both examples do, and their tours above show how.
`dusk` checks that the ball is warm on the side of the warm sun, that the painted panel
has exactly its painted colour, and that the floor gets darker where a shadow falls on
it. `lantern` checks that the sky picture's texels are on screen exactly and slide by
whole pixels, that a fitted shadow is on the platform and not in the air past its
ledge, and that a lantern brightens the crate beside it and leaves the one out of range
alone. The shortest of them is the baked panel:

From `examples/dusk/src/lib.rs`, lines 296-301:

```rust
        let panel = rgb(look(on_screen(Vec3::new(2.0, 0.9, -7.97))));
        println!("  the painted panel {panel:?}");
        t.check(
            "a painted colour arrives unchanged",
            (panel.0 - 220).abs() <= 1 && (panel.1 - 140).abs() <= 1 && (panel.2 - 60).abs() <= 1,
        );
```

On a console and on a PC the sky, baked untextured surfaces, lit meshes and shadows come
out as the same pixels. Baked colour over a texture can differ by a step or two per
channel ([Three platforms](../PLATFORMS.md)), so check textured surfaces with a tolerance.
