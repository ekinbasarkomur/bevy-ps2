# `gallery`

Category: [Examples](README.md) › 3D and models

## What it shows

A small dark room with a stone plinth, and on it one prop at a time, turning slowly: a
toadstool, a crate, a buoy, a lamp and a fern. Each was made in Blender to show one
thing that carries over from Blender to the game:

| Prop | Triangles | What it shows |
|---|---|---|
| Toadstool | 188 | Smooth shading, and colours painted on the corners (no texture) |
| Crate | 12 | A texture |
| Buoy | 212 | Three materials on one mesh, and an animation, "Bob" |
| Lamp | 284 | Three objects with parents (a post, a flame, a glass), and see-through glass |
| Fern | 6 | Shapes cut out of a texture, seen from both sides |

The code shows the other way to use props. In most examples a level asks for its props
itself, with `PropSpawn` objects. Here the game does it by hand: it loads each prop
once, puts one on an entity of its own, and despawns that entity to take the prop away
again with everything under it. That is the pattern for anything a game spawns and
removes while it runs: pickups, shots, enemies.

**Not the examples' gallery.** The web site that shows every example running in a page
is called "the examples' gallery" too, and is another thing altogether: `./x gallery`
(the script `tools/gallery.py`) builds it into `target/gallery/`, and
[The examples' gallery](../gallery.md) describes it. This example is one of the
programs on that site.

## Picture

![A dark green fern on a round stone plinth in a dark room; FERN at the top between two arrows, a line of figures at the bottom](../images/examples/gallery.png)
*The fern on the stand: six triangles. The leaf shapes are holes cut by the texture,
and the leaves are drawn from both sides. The top line is the prop's name; the bottom
line says which of the five it is, how many objects and animations its file has, and
how many triangles were on screen last frame.*

![A lamp on the plinth: a thin dark post, and on it a round glass with a small flame inside](../images/examples/gallery-lamp.png)
*The lamp: three objects, one the child of another. The flame is seen through the
glass.*

![A red toadstool with pale spots on the plinth](../images/examples/gallery-toadstool.png)
*The toadstool, the first prop: no texture, its colours are painted on the mesh's
corners in Blender.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gallery --run` |
| In a browser | `./x web gallery --run` |
| On a console | `./x ps2 gallery --release --run` |
| Its checks | `./x pc gallery --test`, `./x web gallery --test`, `./x ps2 gallery --release --test` |

## Controls

| What | Controller | Keyboard (the PC's window and the web page) |
|---|---|---|
| The next prop | d-pad right, or R1 | right arrow, or E |
| The prop before | d-pad left, or L1 | left arrow, or Q |
| Stop and start the turning | ✕ | Space |
| Turn it by hand | left stick, left and right | A and D |

The keys are the engine's fixed layout
([Keyboard and mouse](../input.md#keyboard-and-mouse)).

**What plays by itself.** In a test and on a console the first 190 frames are a script:
the controller is ignored, the next prop comes every 30 frames, and the checks watch.
After that the gallery is yours. In the PC's window and on the web page it is yours
from the first frame and the checks do not run; F1 (or "Play by itself" on the page)
starts it again with the script
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

## Its assets

Six files in `examples/gallery/assets/`, exported from one Blender file,
`examples/gallery/art/Gallery.blend`: one file per collection, in the folder of its
kind ([The layout](../BLENDER.md#the-layout)).

| File | What is in it | Made how |
|---|---|---|
| `levels/LVL_Gallery.glb` | The room: `Plinth`, `Floor`, a `Camera`, a `Sun`, and an empty called `Stand` on top of the plinth. 228 triangles. No collision collection: nothing walks here | |
| `props/PROP_Toadstool.glb` | One mesh, shaded smooth, with a colour attribute painted on it | [Colours painted on corners](../models/materials.md#a-colour-per-part-or-per-corner) |
| `props/PROP_Crate.glb` | A box with one material that has an image texture | [A texture](../models/materials.md#colour-smooth-shading-and-a-texture) |
| `props/PROP_Buoy.glb` | One mesh with three material slots (`BuoyRed`, `BuoyWhite`, `BuoyLight`) and an NLA track "Bob" | [Animations from Blender](../animation.md#animations-from-blender) |
| `props/PROP_Lamp.glb` | `Post`, with `Flame` and `Glass` as its children; the material `Glass` is blended (in the file: alpha mode `BLEND`) | [Glass, cut-outs and both sides](../models/materials.md#glass-cut-outs-and-both-sides) |
| `props/PROP_Fern.glb` | Six triangles of flat sheets with a texture whose alpha cuts the leaves out (in the file: alpha mode `MASK`, double sided) | the same section |

How each kind of material is set up in Blender, with screenshots of the nodes, is in
[Materials](../BLENDER.md#materials).

The `Stand` empty carries a custom property of this game's own:

```text
Stand    Stand = 1.0     at (0, 0.6, 0): on top of the plinth
```

The engine does not know the name `Stand`. It keeps every property it does not know
for the game to read ([Your own properties](../blender-properties.md#your-own-properties)),
and the code looks for the object that has it. The value is not used, only that the
property is there.

To change a prop, open `art/Gallery.blend`, edit it, and choose **File → Export All
Collections**; the next build converts what changed
([Assets and file names](../assets.md)).

## A tour of the source

### How it is put together

One file, `examples/gallery/src/lib.rs` (330 lines).

| Kind | Name | What it holds |
|---|---|---|
| Resource | `Gallery` | The five loaded props (`SceneId`s), where the stand is, and which prop is shown |
| Component | `Holder` | Marks the one entity the shown prop hangs under |
| Component | `Label` | Which of the two lines of text an entity is: `Name` or `Details` |
| Local to `checks` | `Seen` | What the checks noticed while the script ran |

No states: one screen.

```text
Startup   setup              load the room and five props; find the stand; show the first
First     checks             every frame: note what is on show; frame 190: 12 checks
Update    browse             the script or the controller: next prop, stop, turn
          start_animations   a prop that just appeared plays its first animation
          labels             the two lines of text
```

The three systems of `Update` are chained: they run in this order. The turning itself
is no system of the game's: the holder carries a `Rotate`, and the engine turns it.

### The app

From `examples/gallery/src/lib.rs`, lines 90-99:

```rust
fn main() {
    println!("gallery");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(WALL))
        .add_systems(Startup, setup)
        .add_systems(Update, (browse, start_animations, labels).chain())
        .add_systems(First, checks)
        .run();
}
```

`ClearColor(WALL)` is the dark wall: the room is only a floor and a plinth, and
whatever no triangle covers gets this colour.

### `setup`: a room, a marked place, five props

From `examples/gallery/src/lib.rs`, lines 108-136:

```rust
    let room = scenes
        .load_level("Gallery", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the room: {error:?}"));
    scenes.spawn(room, &mut commands);
    // The object marked `Stand` in Blender says where props go.
    let stand = scenes
        .objects(room)
        .find(|(_, _, properties)| properties.has("Stand"))
        .map(|(_, at, _)| at.translation)
        .expect("the room has no object with a Stand property");
    let props = PROPS
        .iter()
        .map(|name| {
            scenes
                .load(&format!("props/PROP_{name}.scn"), &mut display, &mut meshes)
                .unwrap_or_else(|error| panic!("could not load {name}: {error:?}"))
        })
        .collect();
    // ...
    let gallery = Gallery {
        props,
        stand,
        shown: 0,
    };
    show(&mut commands, &scenes, &gallery, Quat::IDENTITY, SPIN);
    commands.insert_resource(gallery);
```

- The room is a level, loaded and spawned whole; its camera and its sun come with it,
  so the code sets neither ([Scenes from Blender](../blender/in-the-game.md#scenes-from-blender)).
- `scenes.objects(room)` reads the file's objects (name, place, properties) without
  needing their entities, which do not exist yet
  ([Reading the file without spawning](../blender/in-the-game.md#reading-the-file-without-spawning)).
  The code holds no coordinates: move the empty in Blender and props stand elsewhere.
- Each prop is **loaded** here, once: its meshes and textures go into memory and video
  memory, and the game keeps its `SceneId`. Nothing of a prop is on screen until it is
  spawned.

`setup` also prints how much video memory is left for textures, and spawns the two
lines of text ([Text](../2d/text.md#text)).

### `show`: one prop on an entity of the game's own

From `examples/gallery/src/lib.rs`, lines 152-161:

```rust
fn show(commands: &mut Commands, scenes: &Scenes, gallery: &Gallery, turned: Quat, spin: f32) {
    let holder = commands
        .spawn((
            Holder,
            Rotate { speed: spin },
            Transform::from_translation(gallery.stand).with_rotation(turned),
        ))
        .id();
    scenes.spawn_under(gallery.props[gallery.shown], holder, commands);
}
```

Three components make the holder: a marker to find it by, a place, and `Rotate`. That
`Rotate` is the very component a `Rotate` property in Blender puts on an object: a
property is a way of spawning a component, and code can spawn the same one
([The `Rotate` property](../blender-properties.md#the-rotate-property)).
`spawn_under` then makes the prop's objects as children of the holder
([A character on an entity of your own](../blender/in-the-game.md#a-character-on-an-entity-of-your-own)).
Spawning copies nothing: every copy of a scene draws from the same loaded meshes.

`show` is a plain function, not a system. It is called from `setup` and from `browse`,
which hand it their `Commands`.

### `browse`: the script, the controller, and taking a prop away

From `examples/gallery/src/lib.rs`, lines 176-204:

```rust
    let mut step = 0;
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: the next prop every `SHOW_FRAMES` frames.
        if stats.frame > 0 && stats.frame.is_multiple_of(SHOW_FRAMES) {
            step = 1;
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        let pressed = |a, b| gamepad.just_pressed(a) || gamepad.just_pressed(b);
        if pressed(GamepadButton::DPadRight, GamepadButton::RightTrigger) {
            step = 1;
        }
        if pressed(GamepadButton::DPadLeft, GamepadButton::LeftTrigger) {
            step = PROPS.len() - 1;
        }
        if gamepad.just_pressed(GamepadButton::South) {
            rotate.speed = if rotate.speed == 0.0 { SPIN } else { 0.0 };
        }
        let stick = gamepad.left_stick().x;
        if stick.abs() > 0.2 {
            at.rotate_y(stick * 3.0 * time.delta_secs());
        }
    }
    if step != 0 {
        gallery.shown = (gallery.shown + step) % PROPS.len();
        // Despawning the holder takes the prop's entities with it; the new prop starts
        // turned the way the old one was.
        commands.entity(holder).despawn();
        show(&mut commands, &scenes, &gallery, at.rotation, rotate.speed);
    }
```

- **The part that plays by itself** is the first branch. `bevy_ps2::self_play()` is
  true in a test and on a console, and false when a person started the game in a
  window or on a page. The script is one line: every 30th frame, the next prop.
- **The controller**: `just_pressed` is true only in the frame a button goes down, so
  one press is one step ([The controller](../input.md#the-controller)). In Bevy's names
  `LeftTrigger` and `RightTrigger` are L1 and R1, and `South` is ✕. "The prop before"
  is written as four steps forward (`PROPS.len() - 1`), which keeps the number from
  going below zero.
- **Stopping** sets the `Rotate`'s speed to 0: the game changes the component, the
  engine does the rest.
- **Taking a prop away** is one call. `despawn()` on the holder removes it and all its
  children, which are the prop's objects. The loaded scene stays, so showing the prop
  again costs no loading. The new holder gets the old one's rotation and speed, so the
  turning does not jump.

### `start_animations` and `labels`

From `examples/gallery/src/lib.rs`, lines 208-217:

```rust
fn start_animations(
    scenes: Res<Scenes>,
    mut fresh: Query<&mut AnimationPlayer, Added<AnimationPlayer>>,
) {
    for mut player in &mut fresh {
        if scenes.animations(player.scene()).next().is_some() {
            player.play(0);
        }
    }
}
```

`spawn_under` gives the holder the scene's `AnimationPlayer`, which plays nothing until
told to. `Added<AnimationPlayer>` picks up each new one once; if its scene has any
animation, the first is played. Only the buoy has one
([Animations from Blender](../animation.md#animations-from-blender)).

`labels` writes the two lines. It runs its body only when `Gallery` changed or every
25th frame: the triangle count is last frame's ([Frame counters](../debugging.md)), and
writing a `Text` every frame would be work for nothing.

### The checks

`checks` has two halves. Every frame it notes what is on show, into a `Local` (a value
a system keeps for itself between runs):

From `examples/gallery/src/lib.rs`, lines 257-274:

```rust
    let shown = gallery.shown;
    seen.triangles[shown] = seen.triangles[shown].max(stats.triangles);
    for (name, part) in &parts {
        match name.as_str() {
            "Crate" => seen.texture |= part.texture.is_some(),
            "Glass" => seen.see_through |= part.alpha_mode == AlphaMode::Blend,
            "Fern" => {
                seen.cut_out_both_sides |=
                    matches!(part.alpha_mode, AlphaMode::Cutout(_)) && part.double_sided
            }
            _ => {}
        }
    }
    if PROPS[shown] == "Buoy" {
        seen.bobbing |= players
            .iter()
            .any(|player| player.playing() == Some(0) && player.time > 0.1);
    }
```

This is where you can read what a Blender material becomes: fields of the `Mesh3d` on
the object's entity. A texture is `texture: Some(..)`; Render Method Blended is
`alpha_mode: AlphaMode::Blend`; an alpha cut is `AlphaMode::Cutout(..)`; Backface
Culling off is `double_sided: true` ([Materials](../models/materials.md#materials)).
Each prop is on show for only 30 frames, so the checks must note things as they pass
and judge at the end. At frame 190, and only when the script ran, it judges and calls
`t.report()`, after which the gallery goes on, in your hands.

## What it checks

12 checks (`./x pc gallery --test`); the program prints each with `ok` or `FAIL`:

- five props are loaded
- the stand is where the level's custom property says
- one prop is on show, on the stand
- the script went all the way round
- the stand turns the prop
- a prop that is taken away leaves nothing behind
- a prop with more triangles puts more on screen
- the crate has its texture
- the lamp's glass is see-through
- the fern is cut out of its texture and seen from both sides
- the buoy's animation plays
- the prop is in the picture, in front of the wall

What each proves:

| Check | What it proves | What it does not |
|---|---|---|
| five props are loaded | As many props were loaded as `PROPS` has names | Not that there are five: take a name out of `PROPS` and it still passes. (A prop whose file is missing never gets this far: `setup` panics) |
| the stand is where the level's custom property says | The place read through `Stand` is (0, 0.6, 0), to a millimetre | The place is written in the check: move the empty in Blender and it fails |
| one prop is on show, on the stand | Exactly one `Holder` exists, at the stand | |
| the script went all the way round | At frame 190 the crate is on show (six changes: once round the five and one more) and every prop put triangles on screen while it was shown | |
| the stand turns the prop | The holder is turned more than 0.5 radians from where it began: the engine's `Rotate` works on an entity spawned in code, and the rotation was handed from holder to holder | A stand turning the other way passes too |
| a prop that is taken away leaves nothing behind | Something called `Crate` has a mesh and nothing called `Toadstool` has: despawning the holder took the children | Only the toadstool is looked for, not the other three |
| a prop with more triangles puts more on screen | The lamp's frames had at least 200 more triangles than the crate's (284 against 12, the room being the same) | |
| the crate has its texture; the lamp's glass is see-through; the fern is cut out of its texture and seen from both sides | The material settings of Blender arrived as fields of `Mesh3d` | They read the fields; they do not look at the picture |
| the buoy's animation plays | While the buoy was shown, its player was playing animation 0 for more than a tenth of a second | Not that the buoy moved |
| the prop is in the picture, in front of the wall | The pixel at (8, 8) is the wall's colour and the pixel in the middle of the screen is not | One pixel: something is on the stand, whatever it is |

## Ideas to change

Each row is one small edit to `examples/gallery/src/lib.rs` unless it says Blender.
"Run" means the change was made in a copy of the example and `./x pc gallery --test`
was run on it; all 12 checks pass before any change. Put the file back with
`git checkout examples/gallery`.

| Change | What happens | How it was verified |
|---|---|---|
| Another wall: `const WALL: Color = Color(24, 22, 36);` becomes `Color(110, 40, 40)` | The wall behind the room is dark red; the floor and the plinth are meshes and keep their colours (picture below) | Run: all 12 checks still pass. The last check compares a pixel with `WALL`, whatever `WALL` is |
| Never take the old prop away: delete the line `commands.entity(holder).despawn();` in `browse` | The crate appears with the toadstool still inside it (picture below), and then nothing changes any more: `browse` asks for *the* holder with `single_mut()`, there are two now, and it returns at once in every frame | Run: 5 passed, 7 failed, the first of them "one prop is on show, on the stand" |
| A stand that does not turn: `const SPIN: f32 = 0.9;` becomes `0.0` | The props stand still. ✕ cannot start the turning either, because it switches between 0 and `SPIN`. The left stick still turns the prop | Run: 11 passed, 1 failed: "the stand turns the prop" |
| A quicker script: `const SHOW_FRAMES: u32 = 30;` becomes `20` | In a test a new prop comes every 20 frames: nine changes before frame 190, which ends on the fern | Run: 10 passed, 2 failed: "the script went all the way round" and "a prop that is taken away leaves nothing behind". Both have the crate written in them as the prop that is on show at the end |
| Do not start animations: `(browse, start_animations, labels)` becomes `(browse, labels)` | The buoy stands still on the plinth; the bottom line still says it has 1 animation | Run: 11 passed, 1 failed: "the buoy's animation plays" |
| Four props: take `"Fern"` out of `PROPS` and write `[&str; 4]` | The fern is never loaded or shown; going right from the lamp shows the toadstool | Run: 9 passed, 3 failed: "the script went all the way round", "a prop that is taken away leaves nothing behind", "the fern is cut out of its texture and seen from both sides". "five props are loaded" still passes with four: it counts against `PROPS` |
| Turn faster by hand: in `browse`, `stick * 3.0` becomes `stick * 8.0` | The left stick at full tilt turns the prop 8 radians a second instead of 3 | Not run: `browse` multiplies the stick by this number and the frame's seconds. No check uses the stick |
| In Blender: move the empty `Stand` up by a metre, and export | Every prop floats a metre over the plinth: `setup` reads the place from the object with the `Stand` property | Not run. `checks` decides: "the stand is where the level's custom property says" fails (it has (0, 0.6, 0) written in it); "one prop is on show, on the stand" passes, since it compares with the place that was read |

![The crate on the plinth in front of a dark red wall](../images/examples/gallery-red-wall.png)
*Another `WALL`, with the crate on show: only what no triangle covers changes colour.*

![The crate with the red cap of the toadstool sticking out of its top and sides](../images/examples/gallery-piled-up.png)
*Without the `despawn`: the toadstool is still there, inside the crate.*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 141 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 210 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/levels/LVL_Gallery.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 93 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Rotate` at `src/lib.rs` line 156 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 103; `SceneId` at line 64 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Gallery.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Buoy.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 166 |
| [Blend modes: glow and shade](../effects/blend-modes.md) | `Blend` at `src/lib.rs` line 262; `AlphaMode` at line 262 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 170; `GamepadButton` at line 184 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 177 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 202 |
| [Setup and teardown of one object](../lifecycle/objects.md) | `Added` at `src/lib.rs` line 210 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 253 |
| [Materials](../models/materials.md) | `AlphaMode` at `src/lib.rs` line 262; `.double_sided` at line 265 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 278 |
- **Engine types:** [`AlphaMode`](../reference.md#alphamode),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 6 files in `examples/gallery/assets/`, exported from `art/Gallery.blend`
  ([From Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/gallery/src/lib.rs` is all the code; `assets/` holds the five props and the
room with the stand; `art/Gallery.blend` is their source.

## See also

- [Materials](../models/materials.md) and, for the Blender side of each,
  [Materials in Blender](../BLENDER.md#materials).
- [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender): loading,
  spawning, `spawn_under`.
- [Markers and templates](../levels/placing.md#markers-and-templates): props placed by
  a level's markers, the other way of doing what this example does by hand.
- [`PROP_<Name>` collections](../blender/names.md#prop_name-collections): what a prop
  is in Blender.
- [`scene`](scene.md): props placed by the level itself.
- [The examples' gallery](../gallery.md), the web site of the same name, runs this
  example in a page, with its code beside it and its props in a model viewer.
