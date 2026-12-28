# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
uses [Semantic Versioning](https://semver.org/). Before 1.0, minor versions may break APIs.

## [Unreleased]

In one minute, what is new since 0.12.0:

- **Set things up in Blender.** What an object *is* and how it behaves can be typed on it in
  Blender: a guard, a door, a camera that follows, a blade that cuts, a rope. A Blender
  add-on shows the right boxes to fill in. Start with
  [Set up in Blender alone](docs/blender/playground.md), or with
  [From Godot to Blender](docs/workflow/README.md) if you know Godot.
- **Less code for common things.** Characters, enemies that see, hits, shots, blasts, doors
  between levels, ragdolls, ropes, animation from a state: put a component on an entity and
  the engine does the work. ([Characters](docs/characters.md), [Hits](docs/hits.md),
  [Sight](docs/sight.md), [Blasts](docs/blast.md), [Ropes](docs/rope.md).)
- **Large worlds.** Tiles load and unload round the player, far things are drawn with fewer
  triangles or not at all, and the build makes the coarse versions of a model for you.
  ([Large worlds](docs/tiles.md), [The three distances](docs/distances.md),
  [Levels of detail](docs/lod.md), [Occluders](docs/occluders.md).)
- **Game rules you can copy.** Health, teams, armour, what a death does: a small library
  beside the engine, made to be changed. ([Rules are yours](docs/rules.md).)
- **Saves without a stop.** A save can be written while the game goes on, and can survive the
  power going off. ([Saves](docs/saves.md#writing-while-the-game-goes-on).)
- **A new book.** Every feature has a section with code from a real example, and a table
  of changes to try. ([All features](docs/features.md),
  [all examples](docs/examples/README.md).)

A game that uses none of this has none of its code in its program, unless an entry says so.
Most games need no change; a few do: [How to move a game to 0.13](#how-to-move-a-game-to-013).

### What has run on a console

The one place in this file that says it for this version. The guides say it for each feature.

- **28 December 2026**, a PAL PlayStation 2, files through the network: every example ran
  except `oops`, which crashes on purpose. **All that report checks have passed all of them.**
  The tables in the [README](README.md#examples) have a tick for each. It was the second full
  run; the first, on 27 December, found several of the faults that are listed under
  [Fixed](#fixed).
- Three of them needed a second try that day: `workflow`, whose files had not been prepared;
  `gleamway`, whose demo ended before its settings were on the card; and `thicket`, whose
  check expected 3/5 as a PC divides it.
- Every picture with a reference checksum came out with that checksum.
- **The blending of the graphics chip is measured** (`blends`): `Add` and `Subtract` are drawn
  on a PC exactly as on a console. So is the formula for smoothed textures (`bilin`), which
  games are still not offered.
- **Never tried:** a disc image newer than 0.8.0, a USB stick, an NTSC console, a power cut
  while a save in two copies is written, a full or an unformatted memory card, two real
  controllers and their rumble. **No TV was connected:** nobody has looked at, listened to or
  played the new examples, and sound at 60 Hz has not been heard. Only their checks ran.

### How to move a game to 0.13

From **0.12.0**. The compiler finds steps 3, 4, 9 and 10 for you, and the build steps 1 and 8.
**Nothing tells you about steps 2, 5, 6 and 7**: read those. (All 62 examples of 0.12.0 were
compiled against this version: one needed a change, `vu1test`, for step 9.)

1. **Look at the triangles in the build's report.** The build now cuts a model that has too
   many triangles: over 2,000 an object, 1,000 in `characters/`, 4,000 in `levels/`. Before,
   it was used as it came. Models with versions made by hand (`_LOD1`) are never cut. To keep
   every model as it is, write this into `assets/lod.toml`:

   ```toml
   [default]
   LodTopTriangles = 0      # 0: no limit
   ```

   For one object, give it the custom property `NoAutoLod` in Blender.
   ([Automatic levels of detail](docs/lod/automatic.md).)

2. **Switches in Blender that are set to "off".** `SpawnPoint`, `ColliderMarker`, `Trigger` and
   `NoFog` were on as soon as they were there, whatever their value. Now the number 0, an
   unticked box, an empty text and the words `off`, `no` and `false` mean off, for them and for
   `NoGrab` and `Ledge`.

   | On the object | Before | Now | To have it on |
   |---|---|---|---|
   | `Trigger` = 0 | on | off | `Trigger` = 1 |
   | `NoGrab` = `off` | on | off | `NoGrab` = 1 |

   In code, ask with `on` instead of `has`:

   ```rust
   if properties.has("Lit") { .. }   // before: there, whatever its value
   if properties.on("Lit") { .. }    // now: there, and not switched off
   ```

   ([Switches: on and off](docs/blender-properties.md#switches-on-and-off).)

3. **`Lod` is no longer `Copy`**, because it holds any number of meshes. Clone it:

   ```rust
   let lod = *lods.get(rock)?;         // before
   let lod = lods.get(rock)?.clone();  // now
   ```

   Objects named `_LOD4` to `_LOD31` in Blender are versions now too; they were plain
   objects.

4. **`Ledges::iter()` does not know its length.** Ask the ledges:

   ```rust
   let count = ledges.iter().len();    // before
   let count = ledges.len();           // now
   ```

5. **Messages while the clock is paused.** With `Time<Virtual>` paused, a message used to wait
   until the game went on. Now it lives two frames, paused or not. If a reader must hear what
   is sent during the pause, let it run during the pause:

   ```rust
   app.add_systems(Update, pay.run_if(playing));   // before: read it when the game went on
   app.add_systems(Update, pay);                   // now: read it at once
   ```

   ([Pausing a game](docs/lifecycle/pause.md#pausing-a-game).)

6. **Deleting a save that is not there** gives `NotFound` on a memory card too, as on a PC (it
   gave `Ok`):

   ```rust
   saves.delete("run")?;               // before

   match saves.delete("run") {         // now, if you do not care whether it was there
       Ok(()) | Err(SaveError::NotFound) => {}
       Err(error) => return Err(error),
   }
   ```

7. **`./x ps2 <game> --test` always plays by itself**: `self_play_asked()` is true there even
   with a controller plugged in. To play with your hands use `--run`. A test may now be silent
   for 60 seconds before it counts as hung (it was 20).

8. **A level with more than 65,535 collision triangles stops the build.** Before, the rest was
   dropped without a word and you fell through it. Split the level, or make its `COL_`
   collection simpler.

9. **Only if you use the low-level crates:**

   | Before | Now |
   |---|---|
   | `ps2_gs::vu1::fog_ready()` | `vu1.load_fog_programs()` once, then `vu1.fog_ready()` |
   | `packet.len()` for the number of register writes | `packet.writes()`; `len()` is the size in quadwords |
   | `Snapshot::pixel(x, y)` with `x` past the width read the next row | it panics |
   | `ps2_rt::platform::on_exit(f)` gave nothing back | it gives back the function that was there before |

10. **If a name is suddenly "ambiguous"**: `bevy_ps2` has many new names (`Damage`, `Blast`,
    `Rope`, `Ground`, `Model`, `Kind`, `Field` ...). Write the one you mean in your `use` line;
    a name written out wins over a `*`.

From **0.11.0** the same steps are enough. From **0.10.1 or older**, there is also this, which
came with 0.11.0:

- The keyboard on a PC and the web is one fixed layout: Space is ✕, WASD the left stick
  ([keyboard and mouse](docs/input.md#keyboard-and-mouse)).
- `SaveError` has three more values (`NotFormatted`, `CardFull`, `Damaged`): a `match` needs
  them or `_`.
- Bevy's reflection is off; a game that needs it asks for the cargo feature `reflect`.
- `GamepadSettings` does nothing: use the engine's `DeadZone`. Of Bevy's gamepad messages only
  the connection and rumble ones are left.
- A `Sprite`, `Quad` or `Text` with a parent moves with it. Of several cameras with no
  priority, the one made first is drawn.
- `ps2_gs::vu1::Setup` has the fields `fog` and `scroll`: give them as
  `fog: None, scroll: [0.0; 2]`. `Port` is made as `Port(0)`.

**Built on `develop` between 0.12.0 and now?** The rules (`Health`, `Team`, `Resistance`,
`KnockOnHit`, what a death sets off) moved out of `bevy_ps2` into the library `crates/rules`.
Take them from `rules::`, and add the plugin of each rule you use: without it a rule does
nothing. `Hurtbox::scaled(2.0)` is `HurtScale(2.0)` beside the `Hurtbox`. The list of names is in
[the library's reference](docs/rules-reference.md).

### Added

#### Blender and the asset build

- **Your own properties as components.** `app.property::<T>("Name")` turns a custom property
  into a component on every object that has it (`FromProperty`, or `app.property_with` and a
  function). A property that names another object uses `app.property_in_scene`
  (`FromScene`), or `app.property_object` and `app.property_objects`. The first such line
  costs a console program about 106 KiB.
  ([Properties that become components](docs/blender-properties.md#properties-that-become-components).)
- **Kinds.** The property `Kind` says what an object is; `impl Kind for Guard` says in Rust what
  that means: its typed fields with defaults, its components, its systems. About 15 KiB more
  for the first kind. Copies of a prop can change the prop's values; `Ready` tells when
  everything under an object is there; `commands.spawn_kind` and `Model` make one in code; an
  unknown kind stops the build. ([Kinds](docs/workflow/kinds.md),
  [fields](docs/workflow/fields.md), [copies](docs/workflow/copies-and-rules.md).)
- **`Spawner`**: a place that makes objects of a kind, so many, so often, and again when they
  are gone. ([Spawners](docs/workflow/spawners.md).)
- **The engine's components from Blender**, each registered by the game with one line:
  `Character`, `MoveIntent`, `FaceMovement`, `Momentum`, `MoveRelativeTo`, `WalkOn`, `Player`,
  `FollowCamera`, `Follow`, `Follow2d`, `LineOfSight`, `GroundProbe`, `Collider`, `Hurtbox`,
  `Hitbox`, `HitboxWindow`, `Blast`, `BlastOnHit`, the sounds, sparks and flashes of a hit,
  `DespawnWhenFinished`, `AimTarget`, `Rope`, `Occluder`, `DrawDistance`.
  ([All properties](docs/properties.md).)
- **The list of a game's properties**, `assets/properties.json`, written by every `./x` build of
  a game that registers some (`./x props <game>` does only that, `--no-props` skips it). With
  it the build warns about a misspelt name, a wrong type, or a value out of range.
  ([The checks](docs/workflow/checks.md).)
- **A Blender add-on** (Blender 4.2 and later): a panel with the right editor for every
  property of the game and the engine, roles for collections, a check of the whole file, one
  button to export, and distances, sight and hit areas drawn in the 3D view. Its tests need
  Blender and are not in CI. ([The add-on](docs/workflow/addon.md).)
- **Automatic levels of detail.** The build cuts a detailed model down to a triangle budget and
  makes any number of coarser versions with smaller textures, by settings for the game, a
  folder, a file or one object. Versions made by hand always win. 200,000 triangles take
  about 20 seconds the first time and are remembered. ([Automatic levels of detail](docs/lod/automatic.md).)
- **Large meshes cut into pieces**: `DrawCell` cuts a mesh over a grid, so that the far pieces
  can be left out. Off unless set. Meshes with bones, with animation or with versions stay
  whole. ([Pieces](docs/draw-distance.md#large-meshes-cut-them-into-pieces).)
- **Copies by collection instance**: an instance of a `PROP_` collection with `PropSpawn` or
  `InstanceOf` is one shared prop in the game, not another copy of its meshes.
- Lists of numbers (a colour, a vector) and pointers to objects are kept as properties; they
  were left out.

#### Characters and input

- **Characters moved by what they want**: write a `MoveIntent` (a stick, run, jump, crouch) and
  the engine walks the character; the same component for the player and for an enemy.
  `CharacterState` says what it is doing; `Jumped`, `Landed` and `HeldAtLedge` are messages;
  `FaceMovement` and `MoveRelativeTo` turn it and read the stick from the camera's side.
  `Character::walk` stays for a game that does it itself.
  ([Moved by intent](docs/characters/intent.md).)
- **Moves that are not a walk**: `MoveOverride` (a dash, a slide, a plunge, a stand-still),
  `MovePush` (the push of a hit), `Momentum`. During an override the state is
  `CharacterState::Driven`. The first of them adds up to 48 KB to a console
  program. ([Moves](docs/characters/moves.md).)
- **Input as a component**: `PlayerInput(port)` and an `ActionState` on each entity, with held
  time and buffered presses; the game can write the state of an enemy or a demo itself.
  `MoveFromAction` walks a character from it with no system of the game's.
  ([Input as a component](docs/input/more.md#input-as-a-component-actionstate).)
- **Seeing**: `LineOfSight` looks for one entity or for a layer within a range and a cone, past
  walls, with a memory; the answer is in `Seen`, a change is the message `SightChanged`. Many
  viewers take turns. `GroundProbe` finds the ground under a thing that is not a character.
  ([Sight](docs/sight.md).)
- **Following**: `SpringFollow` (a pet, a drone, a camera of your own) and `Follow2d` (a 2D
  camera with a dead zone, a top speed and limits). ([Following](docs/sight/following.md).)
- **A body on a tile map**: `TileBody` and `Move2d` for 2D games, with late and early jumps,
  jumps by the length of the press, ladders and one-way platforms; with no gravity, a body
  seen from above. ([2D bodies](docs/2d/bodies.md).)

#### Hits, blasts and rules

- **Hit areas, shots and projectiles.** `Hitbox` follows a blade and does not pass through thin
  things between two frames; `HitboxWindow` switches it by animation events or by time.
  `Projectile` stops, pierces or bounces; `Launch` and `Magazine` fire it; `Shoot` arrives at
  once; `AimProbe` says what is under the crosshair. Every hit is a `HitLanded` message with a
  `Damage { amount, kind, knock }`; what it means is the game's. `HitGate` asks the game
  before a hit is sent. ([Hits](docs/hits.md).)
- **Blasts**: `Blast` hurts all within a radius once, less with distance, or again and again
  (`Blast::burning`); walls can shelter; `BlastOnHit` sets one off where a hit lands. The
  first adds 68 to 87 KiB to a console program. ([Blasts](docs/blast.md).)
- **Reactions**: `SoundOnHit`, `SoundOnEvent`, `SoundOnEnter`, `BurstOnHit`, `BurstOnEvent`,
  `FlashOnHit`, `DespawnWhenFinished`, for all hits or only some (`HitWhen`).
  ([Reactions](docs/hits/reactions.md).)
- **Aim assist**: `Assist::help` pulls the aim gently onto a target near the middle and slows
  the stick; `AimTarget` and `AimAssist` do it by component, with priorities and without
  flipping between two targets. ([Aim](docs/aim.md).)
- **`crates/rules`, a library of game rules**: health, parts that hurt more, resistance, teams,
  knock-back, what a death does, healing, coming back. One short file and one plugin a
  rule, to use or to copy. ([Rules are yours](docs/rules.md),
  [reference](docs/rules-reference.md).)

#### Animation, ragdolls and ropes

- **Animation from a state**: `AnimateByState<S>` is a table from your own state enum to
  animations; a change is cross-faded. `SpriteAnimByState<S>` does it for sprite sheets. An
  entry can be `driven()`: the game sets its time (a lever, a vault).
  ([Animation from a state machine](docs/animation/states.md).)
- **Animation layers**: up to eight more animations on parts of the body, over the pose or
  added to it, with eased weights. ([Layers](docs/animation/layers.md).)
- **Ragdolls**: `Ragdoll`, a body of points and sticks that goes limp from its pose, falls on
  the level, sleeps when still, and can be dragged or pulled back up. 0.82 ms a step on a
  console for a person of 17 points; at most 48 points.
  ([Ragdolls](docs/collision/ragdolls.md).)
- **Ropes, chains and cables**: `Rope`, held at none, one or both ends, by a point or an
  entity, drawn by an `Instances` beside it. 16 segments cost 0.6 ms a frame on a console,
  0.9 lying on the level, nothing asleep; at most 32 points. The first adds 34 to 37 KiB to a
  console program, 12 to 26 more if it touches the level. ([Ropes](docs/rope.md).)

#### Large worlds and levels

- **A world in tiles**: `Tiles` loads square levels round the player within a time budget and
  gives them back, with collision and grab points across the seams as in one level. Memory
  is in fixed slots. On a console with files through the network the worst frame spent
  about 6 ms loading; from a disc it has not been timed. ([Large worlds](docs/tiles.md).)
- **One picture for all tiles.** An image called `SHARED_...` in Blender is in video memory once,
  whichever tiles and props have it, and is read once. An island of nine tiles with 197 KB of
  pictures each needs 197 KB, not four slots of that size.
  ([How](docs/tiles.md#one-picture-for-all-tiles).)
- **Objects and props by distance**: inside tiles, objects are spawned within `SpawnRadius`,
  prop files read within `LoadRadius`, and versions of a prop (`_LOD1`, `_LOD2`, ...) loaded
  only near their distance. ([Radii](docs/tiles/radii.md).)
- **`Lod` takes any number of meshes**, each with its own texture, and can draw nothing beyond a
  distance (`hide_beyond`, `LodHide`). ([Levels of detail](docs/lod.md).)
- **Draw distance**: with `DrawDistance` nothing 3D farther than so many metres is drawn; it
  goes on moving and animating. `DrawWithin` gives one thing its own distance. On a console a
  ground of 512 m went from 17.8 ms to 7.9 a frame. ([Draw distance](docs/draw-distance.md).)
- **Occluders**: with `Occlusion`, what stands wholly behind a large solid `Occluder` is not
  drawn. It pays in streets (17.8 ms to 11.8 on a console) and costs up to 2 ms where little
  is hidden. ([When it pays](docs/occluders.md#when-it-pays-and-when-it-does-not).)
- **Doors between levels**: `LevelExit` on a trigger, `Traveller` on who may use it,
  `PlaceAtSpawn`, an optional `LevelFade`; `LevelPhase` and the messages `LevelLoaded` (kept
  until the level goes), `LevelUnloaded`, `LevelExitTaken` and `LevelPhaseChanged`.
  ([Level flow](docs/levels/flow.md).)
- `Scenes::keep_ledges()` keeps a level's grab points as it is read, instead of reading its
  file again.

#### Drawing

- **Fog on the vector unit**: a console game with `Fog` draws its fogged meshes there, not on
  the main CPU: 187 triangles took 1.29 ms, 1.18 without fog. Textures that move
  (`UvScroll`) use it too, but only in a game with fog. The picture is not a PC's to the last
  step of colour. ([What fog costs](docs/effects/fog.md#what-fog-costs).)
- `FrameStats::profile.culled_2d` and `culled_billboards` count what was off the screen;
  `Mesh::ball()` and `Mesh::corner_box()` give a mesh's bounds.

#### Saves, engine and tools

- **Saves written in the background**: `Autosave::default().in_background()`,
  `Saves::store_in_background` and `SettingsPlugin::new(..).in_background()`. A card takes 0.7
  to 0.9 seconds for the smallest save, and the game used to stand still for it. Off unless
  asked for; a program with saves grows by 0.6 KB either way. ([Writing while the game goes on](docs/saves.md#writing-while-the-game-goes-on).)
- **Saves in two copies**: `Saves::new(..).in_two_copies()`. Power lost during a write costs that
  write, not the save before it. Off unless asked for; old saves load as before.
  ([When the power goes off](docs/saves.md#when-the-power-goes-off).)
- **Order your systems against the engine's**: `Ps2Systems::ReadInput`, `EarlyJobs`, `Jobs`,
  `LateJobs`, `Draw`, `Present`. A reader after `LateJobs` in `PostUpdate` gets
  `OverlapStarted` in the same frame. ([The engine's place](docs/lifecycle/engine.md).)
- For work close to the machine: `ps2_rt::card`, `Snapshot::row`,
  `ps2_rt::float::{add, sub, mul, div}`, `File::seek_end`, `Decoder` and `Indexer` in
  `ps2-image`, `register_message` and `collision_for` for jobs of your own.
- `test_frames` under `[package.metadata.ps2]` gives a game's web test more than 3,000 frames.
  ([A longer self-test](docs/testing.md#a-longer-self-test-on-the-web).)
- The feature `measure` of `draw-distance`, `city`, `occluders` and `blast` prints times on a
  console.
- **New examples**, each with a page: `actors`, `aim`, `aim-targets`, `auto-lod`, `blast`, `bot`,
  `city`, `doors`, `draw-distance`, `fields`, `fog`, `fullcolour`, `grabs`, `guards`,
  `hitboxes`, `layers`, `lifecycle`, `lod`, `lod-props`, `motor`, `moves`, `occluders`,
  `platformer`, `playground`, `projectiles`, `ragdoll`, `reactions`, `rope`, `states`,
  `streaming`, `surfaces`, `thicket`, `workflow`. ([All examples](docs/examples/README.md).)

### Changed

- **Meshes at the edge of the view cost the main CPU half as much.** Only the parts of a
  mesh that can reach an edge are looked through. In a game with a large level a frame's work
  went from 19.1 ms to 13.5 on average and from 25.6 to 16.4 at worst (console, 28 December
  2026). Pictures are the same to the bit; a mesh that was at the edge takes 5.5 bytes a
  triangle more. ([Clipping](docs/optimise/vu1.md#clipping-and-the-guard-band).)
- **The vector unit draws while the main CPU is still busy.** It used to start when the CPU had
  gone through all solid meshes, and the CPU then waited. In an action game with a textured
  level of 9,000 triangles a frame's work went from 21.7 ms to 16.9 on average (console, 28
  December 2026). Where a triangle that the CPU cut and one of the vector unit's lie on each
  other, the CPU's is now on top: colours there can differ by 1 in 255.
  ([Early kick](docs/optimise/vu1.md#early-kick).)
- **Programs are 5 to 7 % smaller**: release builds compile each crate as one piece. Builds take
  longer.
- **Programs are smaller by a further quarter to a third**: Bevy's code for inserting, spawning,
  queries and registering is compiled once and not once for each type. `rally` 1958 to 1434 KiB,
  `gleamway` 3245 to 2122. What one more system costs is about half. Nothing changes in how you
  use it. For this a third Bevy crate is patched (`patches/bevy_ecs`): a game that names
  `bevy_ecs` itself gets the patched one through `./x`.
  ([All that differs from Bevy as published](docs/inside/what-is-changed-in-bevy.md),
  [how](docs/inside/program-size.md#8-bevys-generic-code-compiled-once),
  [How to keep a game small](docs/optimise/program-size.md#how-to-keep-a-game-small).)
- **Older examples use the new components**: `bricks` (states; 1551 to 1807 KiB), `hopper`
  (2239 KiB, from 1961), `bumps`, `gleamway`, `levels`. What they show is the same; `walker`
  still calls `Character::walk` itself, on purpose.
- `tools/build-vu.sh` runs on a Mac.
- **Less work in every frame** (measured on a console with an action game of 250 level objects
  and a knight of 16 bones; [the table](docs/performance.md#a-frame-of-an-action-game)). The
  pictures and the answers are the same, to the bit:
  - transforms are passed down only to what changed: a character under a large level no longer
    has the whole level looked at. It is one system instead of two, and `quads` and `rally` are
    10 KB smaller for it;
  - meshes certainly out of view are left out before they are listed;
  - `FootIk` and `HandIk` climb a chain of bones once, not once a joint;
  - a `Ragdoll` asleep leaves its bones alone, and so nothing under them is worked out again;
  - a walking character asks far less of the floor it stands on.
- **PC and web draw triangles by rows, not by pixels**: a frame of the same game takes the PC
  about half as long. (The web has the same code; its time was not measured.)

### Fixed

- **On a PC the window did not run evenly.** A picture could come 10 ms late because the system
  woke the game late, or because drawing in software took too long. Now every picture is on time
  to a tenth of a millisecond, measured over 2,839 frames. `PS2_PACE=<file>` writes how even a
  run was. ([Does it run evenly?](docs/PLATFORMS.md#does-it-run-evenly).)

- **`vault_check` stopped a game made of tiles.** Near a ledge it looked for it in the list of a
  single level, which a world of [`Tiles`](docs/tiles.md) does not have. Vaulting, grabbing and
  climbing now work there.
- **Falling through the ground of a wide level.** Collision beyond the 64th cell (256 m at 4 m
  cells) was not found. The cells now grow with the level.
- **No sound at 60 Hz on a console.** The driver was never handed anything.
- **The first frames on a console, and those after a slow one, did not wait for the TV.**
- **2D things a pixel off on a console**, where a sum came out a hair short of a whole number.
- **Debug lines on whole pixels were missing on a console.**
- **Things far off the screen could show up on the other side.** A `Quad` or `Sprite` 4,096
  pixels to the right was drawn in the middle. What is off the screen is no longer sent.
- **A switch from Blender set to "off" was on**: step 2 above.
- **A paused clock kept every message until the game went on**: step 5 above.
- **Saves on a card:** `Saves::list` could come back empty; `Saves::delete`: step 6 above.
- A camera exactly over the corner of a large mesh could count as outside it on a console.
- The build stopped with `KeyError: 'max'` at a number below the smallest allowed.
- **On a PC**, the mouse turns the camera without end (macOS and Windows; Windows not tried); it
  used to stop at the screen's edge.
- `examples/cameras` sets a dead zone: a stick at rest turned its camera.

### Documentation

- **The book is chapters by topic**: what a thing is, the smallest code, the Blender side, the
  examples, what to change, mistakes, costs. New chapters among others: characters, climbing,
  animation, feet and hands, aim, particles, measuring. `docs/examples.md` is gone:
  [Examples](docs/examples/README.md), [All features](docs/features.md) and
  [All properties](docs/properties.md) list everything, with every place that uses it.
- New guides: [How a game runs](docs/lifecycle/README.md),
  [ECS and state machines](docs/ecs-and-state-machines.md),
  [From Godot to Blender](docs/workflow/README.md), [The three distances](docs/distances.md),
  [Settings and environment variables](docs/settings.md).
- [How large the programs are](docs/program-sizes.md): every example's console program, version
  by version, and why it changed. `tools/size-history.py` keeps the record.
- Every public item has a doc comment. `tools/check-docs.py` fails when a feature, property,
  example, setting or link is missing, or when quoted code is no longer in its file.
- [The optimisation catalog](docs/optimise/README.md), the README and the
  [roadmap](docs/ROADMAP.md) go by the console results of 27 and 28 December 2026.

## [0.12.0] - 2026-12-20

The parkour core: collision queries, a character and camera, feet and hands placed by
IK, ledges, climbing on a spring and hit queries. Built and checked on a PC and the web;
**none of it has run on a console yet** (each entry says so).

### Added
- **Hit queries: what a shot, a ball, a punch or a blade meets among the colliders, and
  whose they are.** New methods on `Overlaps`, beside the level's own rays and sweeps
  (nothing that exists answers differently): `ray_colliders` and `sweep_ball_colliders`
  (the first collider, as a `ColliderHit` with its entity, distance, point and normal),
  `first_hit` and `first_ball_hit` (the level or a collider, whichever is first, as a
  `FirstHit`; the collider is asked first so the level is only searched as far as it),
  `hits_in_ball` and `hits_in_capsule` (every collider in a ball or along a capsule in
  any direction, into a list the caller keeps); `View::aimed_at` (what is under the
  middle of the screen); `HitFilter` (layers, an entity skipped such as the shooter,
  triggers only when asked); `HitOnce` (each target counted once a swing); `HitStats`
  (queries and colliders tested). They read the overlap pass's sorted list of where
  colliders were at the end of the last frame, so a question tests only those whose x
  range it crosses; a game that never asks has none of their code. A ball against a box
  meets its rounded edges and corners. With the `debug` feature,
  `DebugDraw::first_hit` and `DebugDraw::capsule_between`. The overlap pass now also
  forgets where its colliders were when the last one goes while touching nothing. The
  surface type of a level hit (stone, grass) is not built: it waits for a game that
  needs it. Guide: [Collision](docs/aim.md#hit-queries-shots-and-swings).
- **`examples/targets`**: a crosshair that turns red over a target; shots that skip the
  shooter's own collider (which the camera's line passes through), pass a trigger and a
  friend on a layer the shot does not see, and stop at the wall in front of the third
  target; a shot into the sky that meets nothing; a blade swung from right to left that
  hits the two crates in front once each over several frames and not the one behind.
  Scripted, 14 checks, passing on the PC and the web; compiles for the console, not run
  on one.
- **A capsule character, crouching and a ledge guard (`Character`, `CharacterShape`).**
  Four new fields on `Character`, each off unless set, so existing games move exactly as
  before (the existing tests pass unchanged): `shape: CharacterShape::Capsule` moves an
  upright capsule from the feet to the head by `sweep_capsule` in Bullet's three stages
  (up by `step`, forward sliding along what it touches in up to four sweeps, down by a
  step more to find the floor; if the raised move is blocked and the move without the
  step goes further, that one), so it feels low walls and beams and never passes
  through a thin wall; `max_drop: Some(metres)` refuses a walk that would drop the feet
  more than that or over nothing, keeping the part of the move along x or z so the
  character slides along an edge (jumps are not limited; `held_at_ledge` says it held);
  `crouching` with `crouch_height`, set by `crouch(&collision, feet, down)`, which
  stands up only where `room_to_stand` finds room (`overlap_capsule`), and a jump while
  crouched stands up first or is not made. Measured on a PC (Apple M4, release, a
  twelve-triangle level, `what_a_walk_costs`): about 0.1 µs a walk for the ball, 0.5 µs
  for the capsule; on the console expected, not measured. Guide:
  [Collision](docs/characters.md#a-capsule-crouching-and-a-ledge-guard).
- **`FollowCamera` tilts, aims over the shoulder, keeps out of walls with a ball, and
  eases with a spring.** New fields, all off by default (the camera's existing tests
  pass unchanged): `tilt_speed` (`.tilt(speed)`) lets the right stick's up and down
  tilt it within `pitch_limits`, kept in `pitch`; `aim` (0 or 1, set by the game each
  frame) eases it at `aim_speed` to `aim_distance` metres from a point `shoulder`
  metres to the right of the target (`.aim_place(distance, shoulder)`); `radius`
  (`.ball(radius)`) sweeps a ball instead of a line against `walls`, so the picture's
  near edge stays out of a room's corner; `spring` (`.spring()`) eases with a
  critically damped spring rather than a share of the gap. `look(...)` is `step` with
  the whole right stick; the job now passes it.
- **`Hidden`**: the entity's meshes and all those under it are not drawn while it is
  on (its shadow stays). For a camera that a wall has brought into the player's head.
  A job, as the other opt-in pieces: a game that never uses it has none of its code.
- **`examples/walker`**: a capsule character that is stopped by a beam standing,
  crouches under it and stays down until there is room, climbs eight stairs to a
  platform 2 m up, is held at the far edge and slides along it, jumps off; a camera
  that tilts with the stick and back, aims over the shoulder, never has its ball in a
  wall, comes into the head when the character backs into a wall (which hides it) and
  eases back out; a box shown and hidden with `Hidden`. Played by a recording, frame
  clock. 15 checks, passing on the PC (PAL and NTSC) and the web.
- Sizes, console release, against `develop` (d474a21) built on the same Mac:
  `hello` unchanged (210,249), `quads` 1,664 bytes larger (1,676,349), `rally` 1,408
  larger (2,164,549). None of the new code is in `quads` (its symbols checked); the
  difference is the compiler's layout (the commit before `Hidden`, with no new code in
  it either, built 3,968 larger), within the guard's margin.
- **Feet on the ground: `FootIk`, and two-bone IK (`two_bone_ik`).** Put a `FootIk` on
  the entity a character was spawned under, naming its hips and its legs' bones, and
  every frame, after the animations and blends, each foot is put on the floor under it
  (in every loaded level's collision), the hips come down when a foot must reach lower,
  and each thigh and shin is turned so the ankle gets there, the knee bending as the
  animation bends it (or towards `pole` where the leg is straight) and the foot kept
  level. `weight` fades it in and out; `Leg::without_foot` serves armatures that end
  at the shins. `two_bone_ik(root, mid, end, target, pole)` is the arithmetic on its
  own, for any two bones, and `turn_in_parent` turns its answer into a bone's
  rotation. No `acos` or `asin`: the law of cosines on squared lengths, the knee's
  offset by Heron's product (which keeps its digits when the limb is nearly straight),
  and the turns built from two frames of directions. A unit test of 20 000 random
  limbs matches the textbook `acos` answer, worked out in double precision, within
  0.1 mm (the same answer in single precision was itself off by 0.4 mm in one case near a
  straight limb). It is a job ranked after every other (`jobs::POSE`): a game without
  a `FootIk` has none of its code. Sizes against `develop` built on the same Mac:
  console `hello` unchanged, `quads` and `rally` 4,224 bytes smaller; web `hello`
  unchanged, `quads` 5,705 and `rally` 6,287 bytes smaller (the compiler's layout
  after the jobs' ranks changed; nothing of the IK is in them). Its cost on a console is expected
  to be a few hundred float operations a character a frame, not measured. Guide:
  [More for models](docs/ik.md#feet-on-the-ground).
- **`examples/feet`**: a figure of boxes on nine bones (made by
  `examples/feet/make-assets.py`, with "Stand" and "March") across a slope and on
  stairs made in code. 11 checks, passing on the PC and the web: both soles within 3 cm
  of the floor under them across a 13° slope and with one foot on each of two steps,
  the hips lowered by the step, both knees bending forwards, both feet placed while
  marching. Builds for the console (2,034 KiB of RAM); **not run on one yet**.
- **Grab points (ledges) and vaulting: `Ledges`, `vault_check`.** The asset converter
  finds the edges a character can take hold of in a `COL_` collection (a floor within
  37° of level over a wall within 20° of upright, sharing the edge; the ground at least
  0.5 m below in front; 1.8 m of room above, 0.3 m in; at least 0.3 m long), cuts them
  into 4 m squares and writes them at the very end of the file, after the collision
  cell, ending in their length and "LDGE"; it prints the count, and `--report` lists
  it per file. In Blender, `NoGrab` on an object keeps its edges out, `Ledge` makes the
  open edges of its floors count; `--ledge-top`, `--ledge-wall`, `--ledge-length`,
  `--ledge-drop`, `--ledge-headroom` and `--ledge-cell` change the rule. Same input,
  same bytes. In the game, `Ledges::load("<level>")` reads them (the scene loader stops
  before them, so a game that never asks has neither their bytes in memory nor any of
  this code), `Ledges::find` finds the same in a level made in code (on FFNano's
  island both give 128 pieces, 200.2 m), `Ledges::near(point, reach)` looks only at the
  squares within reach and allocates nothing, and `vault_check(collision, ledges,
  feet, facing, &Climber)` says whether the ledge in front can be vaulted (onto it, or
  over a thin wall: `Vault`) or grabbed (`Grab`: where to hang, and where to stand
  after climbing up). `DebugDraw::ledges` draws them. Measured on a PC (Apple M-series,
  release, not a console): `near` within 1 m on FFNano's island 0.03 µs, `vault_check`
  0.06 µs on average over 10 000 points; on a console both are expected to stay well
  under the plan's 50 µs, not measured. Sizes against `develop` built on the same Mac:
  console `hello` unchanged, `quads` +1,536 and `rally` +2,176 bytes, web `hello`
  unchanged, `quads` +177 and `rally` −2,031 bytes, none of it grab code (no symbol of
  it is in them: the compiler's layout moved with one more module). The converted
  `COL_` files of the examples grow by 0 to 1.9 KB. Guide:
  [Grab points and vaulting](docs/climbing.md#grab-points-and-vaulting).
- **`examples/ledges`**: a character walks along a row of blocks made in code, vaults a
  fence (0.8 m) and a block (1.1 m), grabs a 2.1 m block, hangs and pulls itself up
  (✕), lets go with □ or ○, and finds no ledge on a block under a low roof. 11 checks,
  passing on the PC and the web. Builds for the console (1,991 KiB of RAM); **not run on
  one yet**.
- **A critically damped spring: `Spring`.** Moves a value towards a target as fast as
  it can without passing it, with the spring's exact solution (one `exp` a step), so the
  same for any length of frame and stable however stiff: `Spring::new(omega)`,
  `Spring::half_life(s)`, `Spring::settling(s)` (99 % of the way), `step(&mut value,
  &mut velocity, target, seconds)` for `f32`, `Vec2`, `Vec3`, `Vec3A`, `Vec4`,
  `rotate` for a `Quat`, and `at(seconds) -> SpringStep` for a fixed step. Unit tests:
  from rest it never passes its target (four stiffnesses, four frame lengths, 2,000
  steps each); half way and 99 % in the times it says; one step of 0.6 s and 300 steps
  of 2 ms end within 0.1 mm; following a moving target it stays behind it. Plain
  arithmetic, no system. (`FollowCamera`'s spring, from the camera work, has its own
  step with an approximated `exp`; it could use this one.)
- **Climbing: `Climb`, `ClimbInput`, `ClimbRules`, `ClimbState`.** From a `Grab` of
  `vault_check`, `Climb::start` takes hold of the ledge; each frame `update` reads the
  controls and moves the character: along the ledge (on to the next piece where the
  converter cut it), up to a ledge above within reach (straight up or, with the stick,
  up and across), over the top onto `Grab::up_to`, or off it. The body hangs from the
  hands on a `Spring` (out from the wall below them, pushed further out past anything
  that sticks out), each move swept through the level and sliding along what it
  touches; the hands hold the ledge `grip` to each side, no further than its end, and
  move to a new hold on their own spring. `ClimbState` (`Hanging`, `Shuffling`,
  `ReachingUp`, `PullingUp`, `ClimbedUp`, `Dropped`) is for the game's animation and its
  own state machine. Plain data and a method: a game without one has none of its code.
  Five unit tests (hanging without passing the hang point, along a ledge across a cut
  and stopping at its end, up and over, letting go, the same at 50 and 60 frames a
  second). Measured on a PC (Apple M-series, release, not a console): at most 8 µs a
  frame in `examples/climb`; on a console expected well under 0.1 ms, not measured.
  Guide: [Climbing](docs/climbing/climb.md#climbing).
- **Hands on points: `HandIk`.** Arms turned at the shoulder and elbow
  (`two_bone_ik`) so each hand reaches a point the game sets each frame (`targets`),
  the elbows bending backwards and out; arms named with `Leg` (an arm without a hand
  bone: `Leg::without_foot(upper, fore, hand_length)`). A job ranked with `FootIk`
  after the animations: a game without one has none of its code. Guide:
  [More for models](docs/ik.md#hands-on-points).
- **`examples/climb`**: a figure of boxes on thirteen bones (made by
  `examples/climb/make-assets.py`, arms without hand bones, no climbing animation)
  grabs a shelf on a wall made in code, lets go, grabs it again, moves along it across
  the cut between two ledge pieces, reaches up and across to the top of the wall and
  pulls itself up. 9 checks, passing on the PC and the web: the body never more than
  1 mm past where its spring pulls it (0.0 mm measured), the climb's hands on the ledge
  within 1 cm while hanging (0.0), the figure's hands within 3 cm of them (7.3 mm), it
  ends standing on top. Builds for the console (2,145 KiB of RAM); **not run on one
  yet**.
- `vault_check`: a vault or a climb over the top "beyond a thin wall" now needs a clear
  line over the top to where the feet land. A shelf on a thick wall offered a landing
  inside the wall. `examples/ledges` and its unit tests are unchanged.
- Sizes of the three guarded programs with climbing, springs and `HandIk` against
  `develop` (c3a6245) built on the same Mac: console `hello` unchanged, `quads`
  +5,248 and `rally` +4,736 bytes, none of it climbing code (no symbol of it is in
  them; the difference is the compiler inlining `render::draw` and the transform
  systems differently), web `hello` unchanged, `quads` −6,892 and `rally` −6,888
  bytes. All within the size guard's margins.

- **Collision questions for things that move** (`docs/collision.md`, sections 2b and
  2c; `examples/sweeps`). Beside `ground`, `push_out`, `ray` and `segment`, which are
  unchanged:
  - `Collision::sweep_ball(from, to, radius)` and `sweep_capsule(from, to, radius,
    half_height)` (an upright capsule): where a moving shape first touches the level,
    as a `SweepHit` (time 0 to 1, distance, centre, point, normal, triangle). Exact
    against each triangle's face, edges and corners, so nothing passes through a thin
    wall at any speed; checked against trying every triangle on 400 random moves, and
    on walls, edges, corners, steps and a beam. A shape already in a surface is held
    only if it moves further in.
  - `closest_point(point, max_distance) -> Option<Nearest>`, `overlap_ball`,
    `overlap_capsule` ("room to stand up?"), `overlap_ball_into` (the triangles, into a
    list you keep), `triangle(index)`.
  - `CollisionStats`: running totals of questions, lookup cells and triangles they
    looked at, for every collision question (the old ones too); the frame log prints a
    frame's share as `collision_queries`, `collision_cells`, `collision_triangles`.
  - `DebugDraw::collision_near`, `capsule` and `sweep_hit` (with the `debug` feature).
  - **The lookup cell can be other than 4 m**: `Collision::from_triangles_with_cell`,
    `Collision::suggested_cell`, `cell_size`. The asset converter chooses a cell for
    each `COL_` file (the middle of its triangles' sizes seen from above, 1 to 8 m),
    writes it at the end of the file where older engines stop reading, and prints it;
    `./x <platform> <game> --report` lists it. The engine uses it only after
    `Scenes::use_converter_cells(true)`; otherwise 4 m as before. Measured on a PC (the
    `cell_sizes` test): a level of even 1.2 m triangles (the Pond) tries 30 to 60 %
    fewer triangles per question with its 1.5 m cell; FFNano's island, whose triangles
    are of very different sizes, gets 6.5 m and tries 20 to 60 % more, so 4 m stays the
    default. Console: expected, not measured.
- `examples/sweeps`: a ball that bounces round a small level and a capsule that walks
  into a step and along a beam, both by sweeps, never ending a frame inside anything;
  12 checks.

### Fixed

- The frame log prints its block one line a frame. Printed in one frame it took about 17 ms on a console, so `rally --test` built with it failed "every frame fits its time budget" (24 ms at frame 400) under every build setting.
- PC window on a Mac: a click now gives the game the mouse. minifb 0.29 tells whether the window is in front the other way round on macOS, so the mouse never turned the camera there.

## [0.11.0] - 2026-12-20

### Housekeeping

- A program no longer carries the paths of the machine it was built on (the builder's
  home folder, and with it their user name): `./x` and the gallery have rustc write
  them as `/home`, `/cargo`, `/rustc`, `/bevy-ps2` and `/game`. Programs come out the
  same size on every machine, and a little smaller. The Blender files under
  `examples/*/art/` no longer name the folder they were saved in.
- Branches: features are merged into `develop`, and `develop` into `main` after the
  console run. CI runs on a push to either and on pull requests into either; a
  feature branch on its own no longer starts a run.
- Clippy is clean across the workspace, with and without the `window` and `debug`
  features, and CI now fails on a clippy warning (`-D warnings`). Where a finding is
  the design (a Bevy system's many parameters, loops kept as they were timed on a
  console) it is allowed at that one place, with the reason beside it.
- Solid meshes are drawn in the order they come in; only see-through ones are sorted.
  Before, an unstable sort was free to reorder solid meshes, and where two solid
  surfaces shared a depth the picture depended on it.

### Changed
- **Four parts of Bevy left out: programs a quarter smaller, a frame slightly
  faster.** Measured on a console: `rally` 2,823 KiB to 2,111 KiB and 7.15 ms to
  6.96 ms of work a frame (the mean over frames 100 to 700 of the same race), `quads`
  2,350 KiB to 1,633 KiB, `gleamway` 3,708 KiB to 3,400 KiB; every check passed. What
  each gives up:
  - **Bevy's reflection is off**: about 430 KiB. bevy_input 0.20.1 did not build its
    gamepad module without reflection, because of one import without a `cfg`;
    `patches/bevy_input` fixes that line. A game that uses `App::register_type` or
    `#[derive(Reflect)]` turns on the new `reflect` feature of bevy_ps2. Without it,
    `small_app()` is the same as `App::new()`.
  - **The time plugin's work is done in place**: `Ps2Plugin` sets up the clocks, the
    fixed-step loop and delayed commands itself instead of adding Bevy's `TimePlugin`,
    and leaves out the system that silences delayed commands when the app exits. 75 KiB.
  - **The controllers fill in `Gamepad` themselves**, without Bevy's `InputPlugin`:
    `GamepadSettings` no longer changes anything (the plugin's `DeadZone` does that
    job), and of Bevy's gamepad messages only `GamepadConnectionEvent` and
    `GamepadRumbleRequest` remain. 132 KiB.
  - **No parent check for `GlobalTransform`**: Bevy's warning when a child's parent has
    no `GlobalTransform` is gone. It could only be printed through a logger, and no
    build has one. 96 KiB.

### Added
- **Build settings for the console.** `./x ps2 <game> --release --opt=<setting>`
  builds the console program optimised for speed (`default`, as before) or for size:
  `size`, `size-one-unit`, `size-fast-frame` (size, except the code a frame spends its
  time in) and `size-fast-engine`, each a cargo file in `tools/build-settings/`.
  `--opt=all` builds a game in every setting, keeps each program as
  `<game>-<setting>.elf`, prints a table of their sizes, and with `--test` runs each on
  the console in turn. Measured on a console over frames 100 to 400, `rally` takes 6.88 ms of
  work a frame in `default` (2,117 KiB), 7.15 ms in `size-fast-engine` (1,822 KiB),
  7.53 ms in `size-one-unit` (1,229 KiB), 7.60 ms in `size-fast-frame` (1,292 KiB) and
  8.16 ms in `size` (1,283 KiB). 22 functions of
  bevy_ps2 that a frame spends its time in are marked `#[optimize(speed)]` for it; in
  `default` they change nothing. PC and web builds refuse `--opt`. A game in its own
  repository takes it through its own `./x`. CI builds `hello`, `quads` and `rally` in
  every setting; every other example in the default one. See
  [Build settings for the console](docs/build-settings.md).
- **Tools for measuring program size and frame time.** The `frame-log` feature of
  bevy_ps2 sums every timing counter of `FrameStats` over the frames named by
  `PS2_FRAME_LOG=FROM..TO` (default `100..700`), prints them as one block and lets the game
  go on, so a `--test` run gives the block and the game's verdict; off (the default), nothing of it is compiled in. `./x` passes cargo features
  on with `--features=<list>`. `tools/size-by-crate.py` lists a console program's size
  by crate, or the difference between two programs. See docs/performance.md. The frame
  log timed the build settings above on a console.
- **The mouse, and one fixed layout for every game.** In the PC's window and in a
  browser the keyboard and mouse imitate the whole controller in port 1: W A S D are
  the left stick (full tilt; two keys are the stick's corner), the mouse is the right
  stick, Space ✕, C □, V ○, F △ (placed like the controller's diamond), the left mouse
  button R2, the right one L2, Q and E L1 and R1, left Shift L3, the middle mouse button
  R3, Enter START, Tab SELECT, and the arrow keys the d-pad. The mouse's stick springs
  back to the centre when the mouse stops (half of it is left each frame), and 16 pixels
  a frame is full tilt; the numbers are the same in the window and the page, and a test
  keeps `crates/bevy_ps2/src/desktop/keys.rs` and `web/player.js` equal. On the page a
  click on the picture takes the mouse (pointer lock) and Escape gives it back; while
  the game has the keyboard, Space, the arrows, Tab, F and the right click no longer
  scroll, move focus, search or open a menu. In the window a click takes the mouse and
  hides the cursor, and Escape gives it back. A gamepad in the browser adds to the
  keyboard and mouse in port 1. [Input](docs/input.md#keyboard-and-mouse).
- **Games do not play themselves when a person plays.** `bevy_ps2::self_play()` is
  true on the console and under every test runner, and false in the PC's window and on
  the web page and the gallery's player; the examples that drive themselves (a
  recording or a script, for their checks) now start their script only when it is true.
  So a person who opens a game gets the controller from the first frame, while tests and
  the console run as before, with every check and checksum unchanged. F1 (window and
  page) or **Play by itself** (page and gallery) starts the game again playing by itself
  exactly as its test does, and F1 again gives it back to the player.
  `bevy_ps2::self_play_asked()` says the player asked for that.
  [Input](docs/input/more.md#games-that-play-by-themselves).
- **Bevy's vector maths on the vector unit VU0.** On a console every function gives
  exactly the FPU's result (selftest 28 of 28), each runs 3 to 18 times faster than on
  the FPU, and a frame's work went down by 12.8 % in `puppet` (3 970 to 3 434 µs, three
  runs each) and 4.3 % in `rally` (7 173 to 6 862 µs); the pictures with a checksum did
  not change. See [Vector maths on VU0](docs/vu0.md).
  - `ps2_rt::vu0`: `mat4_mul_mat4`, `mat4_mul_vec4`, `mat4_mul_points`,
    `affine_mul_affine`, `affine_transform_point3a`, `transform_compose`, `vec3a_cross`
    and `skin_point_normal`, each the same as one glam expression. On the console they
    run on VU0 in macro mode (instructions written as `.word`s, held by a test to the
    words of the ps2dev toolchain's GNU assembler), in glam's order of operations; on
    PC and web they are that glam expression, so nothing changes there.
  - Used by the engine on the console only where the data is already 16-byte aligned or
    the work outweighs a copy: passing transforms down to children (a parent's
    `GlobalTransform` times a child's `Transform`, loaded straight from the components),
    skinned meshes (each bone's matrix, and every bent position and direction), and
    meshes cut at the edge of the view (their positions into clip space).
  - Bevy's `Transform` is `#[repr(C)]` (a patched `bevy_transform`, see
    `patches/bevy_transform/PATCH.md`): translation at byte 0, rotation at 16, scale at
    32, each loadable in one go. The size is unchanged.
  - `selftest` compares every function with glam on the FPU and prints the largest
    difference, and on the console the cycles each side takes.
  - On the PS2, `a × b` and `b × a` can differ in the last bit. The first console run
    found skinning 16 units in the last place from the FPU: VU0 multiplied some pairs
    the other way round from the compiler's FPU code. It now multiplies every pair in
    the FPU code's order (docs/vu0.md, "Why the same sum can come out different").
  - Console programs got a little smaller: puppet by 3 264 bytes, quads by 712, rally by
    272.
- **The examples' gallery.** `./x gallery --run` builds every example for the web and
  serves one static site from `target/gallery/`: a page of cards with a picture of each
  example (taken under Node while the site is built), and a page per example with the
  game running, its `//!` header as readable text, its code with line numbers and
  colours, and a browser for its files. Pictures are shown enlarged with their size,
  colours and video memory; sounds get a player; scenes are shown in 3D by a small
  program made with the engine (`tools/viewer`), so a model looks as it does in a game,
  with its figures beside it and its animations playing. The guides in `docs/` are
  turned into pages of the site. No library from elsewhere and no network: the code
  colouring and the Markdown renderer are written for it. Examples a web page cannot
  run are shown with their code and the reason. Nothing is published; see
  [The examples' gallery](docs/gallery.md). `python3 tools/gallery.py --self-test`
  checks it, and CI runs that in the web job.
  - `web/player.js`: what `web/index.html` did with a game (keys, gamepads, rumble,
    the picture, the end message) is now a module that the gallery's pages use too.
    The page of `./x web <game> --run` behaves as before; a web build is now three
    files beside the program (`index.html`, `ps2.js`, `player.js`).
  - **The book as a documentation site.** On the site, `docs/` is a book of its own
    pages (`docs/index.html`, `docs/<page>.html`): a sidebar of categories and pages in
    reading order, built from `docs/README.md`; the page's headings beside it; previous
    and next at the bottom; a search over every page's titles, headings and first words,
    from an index written with the site; light or dark as the system is; a copy button
    on each code sample; usable on a phone. A path such as `examples/dusk` written in a
    guide now links to the example's page. `./x gallery --docs` writes only the book, in
    about a second. `docs/README.md` is in five categories (Start here; How Bevy runs on
    a PS2; Making a game; Testing and shipping; Reference and project), with four new
    pages begun in the first two.
- **Particles.** Not run on a console yet: everything here passes on a PC and on the
  web and compiles for the console, and its times there are not known. A new example,
  `embers` (34 checks on PC and web), and a new section,
  [Particles](docs/particles.md#emitters).
  - `Emitter`, a component that holds a fixed number of particles in an array made
    once: no entity per particle, nothing allocated while it runs. A rate (so many a
    second) and bursts (`emitter.burst(n)`), a lifetime, a start velocity with a
    `Spread` (a cone or a box), gravity, drag, size, colour (four steps) and opacity
    over a particle's life, an optional picture (a `SpriteSheet` frame), particles
    that stay behind or move with the emitter (`local`), and `Emitter::burst_once`,
    whose entity despawns itself when its last particle has died.
  - 2D emitters (`Emitter::new_2d`: pixels, among quads and sprites by
    `translation.z`) and 3D ones (`Emitter::new_3d`: metres, sized by distance,
    hidden by solid things in front, drawn among the see-through meshes by the
    emitter's distance). Added to the picture (`Blend::Add`) unless the entity has a
    `Blend` of its own.
  - Each emitter is one run of rectangles of the graphics chip: 3 register writes a
    particle, 5 with a picture. At most 4096 particles (`Emitter::MOST`) are drawn in
    a frame; more are left out, never an error.
  - Every emitter has its own seeded random numbers (`emitter.seed(n)`, or a seed
    from a counter), so with a fixed clock the same particles come out on a PC and on
    the web, in debug and release builds.
  - `FrameStats::particles`, and `Profile::particle_step_micros` and
    `particle_draw_micros`.
  - `ps2-gs`: `Screen::points_begin` and `Screen::points_add`, a run of rectangles
    with a colour, an alpha and a depth each, positioned to a sixteenth of a pixel.
  - A game without an `Emitter` has none of this in its program: the emitters' job
    and their drawing are put in place by the first emitter that is made.
  - `examples/sparks` stays as it is, particles made by hand from quads: its checks
    count one entity and one `Quad` for each spark, which an emitter does not have.
- **A picture as the sky, a shadow that follows the ground, point lights.** Not run on
  a console yet: all three pass on a PC and the web and compile for the console. A new
  example, `lantern` (24 checks, one checksum on PC debug, PC release and the web), and
  new sections in [Light, shadows and sky](docs/lighting.md). A game that uses none of
  them draws exactly what it drew before.
  - `SkyPicture`, a resource: a wide strip drawn over the `Sky`'s colours, as two or
    three sprites before anything 3D. It slides by whole pixels as the camera turns,
    comes round after a full turn, and follows the horizon. Every texel covers a whole
    number of screen pixels, so nearest-texel sampling is exact. A 256x128 picture
    with a palette takes 33 KB of video memory.
  - `BlobShadow::fitted()` (the field `BlobShadow::fitted`): the shadow is laid over
    the ground point by point. It runs on across a change of slope, is cut off at a
    ledge and goes down a stair in pieces. 9 to 25 floor look-ups a shadow instead of
    1, so it is a setting; the flat disc stays the default and is drawn as before.
    Code that builds a `BlobShadow` field by field without `..BlobShadow::new(r)` needs
    the new field.
  - `PointLight`, a component: a light at a place for the meshes coloured lights
    light. Each mesh takes one amount of light from the point lights near it, folded
    into the lit program's existing inputs (one of the three directional lights, if a
    sun leaves one free, and the light from all around). Right for crates and
    characters, wrong for big meshes; no new vector-unit program.
- **Blend modes.** Not run on a console yet, and one part of it is not measured
  either: see the last point. A new example, `mixes` (41 checks on PC and web), and a
  new page, [Effects](docs/effects.md).
  - `Blend`, a component beside a `Quad`, a `Sprite` or a `Mesh3d`: `Over` (the
    default, what everything did so far), `Add` (the thing times its alpha is added to
    what is behind it: glows, fire, sparks) and `Subtract` (taken away from it: dark
    smoke, shade). An entity without it is drawn as before, and a game that uses no
    `Blend` sends the graphics chip exactly what it sent before.
  - A mesh with `Add` or `Subtract` is see-through whatever its `alpha_mode`: drawn
    after the solid meshes, farthest first, with the depth test on and depth writing
    off. It works on the vector unit and on the CPU's clipping path. The mode is one
    register of the chip; before changing it for a mesh the engine waits for the
    vector unit to draw what is queued (its batches cannot carry the setting), so
    glows that follow each other share the wait.
  - From Blender: the custom property `Blend` = `add` or `subtract` on an object gives
    its meshes the component. No change to the scene file format.
  - `ps2-gs`: `regs::ALPHA_ADD`, `regs::ALPHA_SUBTRACT`, `Screen::blending` and
    `Screen::rect_blended`.
  - The software graphics chip implements the ALPHA register's formula,
    `((A - B) * C >> 7) + D`, with every documented choice of A, B, C (source alpha,
    destination alpha, the fixed value) and D, and COLCLAMP (stop at 0 and 255, or wrap
    around). **This arithmetic is from the chip's public documentation, not measured
    on a console**, except for ordinary transparency, which was measured before and
    comes out unchanged. A new measuring program, `examples/blends` (14 grids of 512
    blended cells, each compared with the formula), is the measurement to run on a
    console; until then a picture with `Add` or `Subtract` is the model's, and `mixes`
    prints its checksum as such.
- **Display options.** Not run on a console yet: everything here passes on a PC and on
  the web and compiles for the console. A new example, `display` (16 checks), and a
  guide, [Display options](docs/display.md). A game that sets nothing is unchanged: the
  five reference checksums and every other example's checks are what they were.
  - `DisplaySettings { region, clock, aspect }`, a resource the game inserts before
    `Ps2Plugin`. Inserted too late, the program says so.
  - `region: Some(Region::Pal)` or `Some(Region::Ntsc)` puts out that TV standard on
    any console (the "60 Hz mode" of European games); `None` is the console's own, as
    before. `Region` is exported from `bevy_ps2`; `ps2_gs::Screen::init_in(region)` is
    the call underneath, and `Region::hz()` and `Display::hz()` give the 50 or 60.
  - `Clock::Frame`: every update moves `Time` by exactly one TV frame (1/50 s or
    1/60 s) and `FixedUpdate` runs once per update. A game written with
    `delta_secs()` keeps its speed at 50 and 60 Hz, a run gives the same numbers every
    time, and a late frame slows the game down instead of making it jump. It is Bevy's
    `TimeUpdateStrategy::ManualDuration`, set by the plugin. Measured on a PC:
    `examples/scene` printed three different checksums of its picture in three runs
    (0x099d2a46, 0x14a38d53, 0x080d1258) and 0xe44edf72 three times out of three with
    `PS2_CLOCK=frame`.
  - `Aspect::Wide` and `Display::set_aspect`: the picture is drawn for a TV set to
    16:9. The frame buffer is the same; the 3D camera sees a third more to the sides
    (`View` takes the shape from the display, the one place it enters the maths); 2D is
    unchanged, and `Aspect::squeeze()` is the 0.75 a game multiplies a width by to keep
    a shape round. The PC's window opens at 16:9 and the web page's canvas takes that
    shape, through a new export (`ps2_frame_wide`) that an older page does not read.
  - On a PC, `PS2_CLOCK=frame|real` and `PS2_ASPECT=wide|standard` override the game's
    choice, for trying a game another way without changing it.
- **A build report.** Every `./x` build ends with one line on what the game's assets
  hold (meshes and triangles, textures and the video memory they take in the graphics
  chip's own blocks, sound, bytes) and warns when a PS2's budget is exceeded or close:
  video memory after the screen and depth buffers, a texture over 512x512, the assets
  against the heap, the program against its 4 MiB. `--report` prints the lists
  (`tools/build-report.py`; [Performance](docs/performance.md#the-build-report)). It
  works for a game outside the repository too. Not compared with a console build yet.
- **The web page says when a program has ended**: `The program ended (status N).`, or
  `The program stopped with an error: …` after a panic or a crash, under the last
  picture. `load()` in `web/ps2.js` gives the message as `error`.
- **Debugging tools.** Not run on a console yet: everything here passes on a PC and on
  the web and compiles for the console; what it costs there is unmeasured. A new
  example, `debugs` (41 checks), and a new guide, [Debugging a running
  game](docs/debugging.md). All of it is behind the new `debug` feature of `bevy_ps2`
  and the opt-in `DebugPlugin`: a game that asks for neither is the same size to the
  byte (`quads` for the web: 2 988 238 bytes before and after).
  - `DebugDraw`: lines, rays, dots, crosses, boxes, circles, balls, grids and labels
    for one frame, in the 3D world or in 2D, drawn after the scene; over everything
    or, with `depth_test`, hidden by what is nearer. Room for 2048 lines and 64 labels
    is set aside once; nothing is allocated per frame and what does not fit is
    counted. Two flags show every `Collider` (triggers in another colour) and the
    triangles of the level's `Collision`. A line is two flat triangles: the software
    model of the graphics chip has no line rasteriser, and none is added unmeasured.
  - `DebugOverlay`: a panel with a bar for the frame's work and for each part of
    `FrameStats::profile` against the 20 ms / 16.7 ms budget, and triangles, meshes on
    the vector unit and the CPU, memory in use and at most, free video memory and
    entities. Placed with an `Anchor` inside the `SafeArea`. Hidden it costs nothing;
    it has no entities. `OverlayReadout` has its numbers.
  - `FlyCamera`: a free camera that takes over from the picture's viewpoint (left
    stick moves, right stick looks, L1/R1 down/up, R2 faster) and freezes the game
    underneath unless told not to.
  - `DebugTime`: pause, a step of exactly N frames and slow motion, through Bevy's
    `Time<Virtual>`; what reads `Time<Real>` (the UI kit) goes on.
  - `DebugKeys`: the button combinations (SELECT + L1 + R1 for the overlay, and five
    more), each settable or switched off.
- **Fog by distance, and textures that move.** Not run on a console yet: everything
  here passes on a PC and on the web and compiles for the console. A new example,
  `mist` (17 checks), and a new page, [Effects](docs/effects.md).
  - `Fog` (resource): a colour, a start and an end distance. Every mesh fades into the
    colour with its depth in front of the camera, lit and baked ones alike; `NoFog`
    beside a `Mesh3d` leaves it out. The `Sky` is not fogged: with the fog in the sky's
    horizon colour, the far end of a level joins the horizon. A `BlobShadow` fades
    with the ground under it.
  - `UvScroll` (component): a mesh's texture slides across it by a speed in turns a
    second, or is placed by an offset the game writes; the offset is kept within one
    turn. From Blender: the custom properties `ScrollU`, `ScrollV` and `NoFog`.
  - The software model of the graphics chip draws fogged triangles (PRIM's FGE bit,
    XYZF2, FOGCOL). **Its fog arithmetic is from open documentation, not measured**:
    the mix is `(colour * F + fog colour * (256 - F)) >> 8`, and F is stepped across a
    triangle the way a colour channel is, which is an assumption. `mist` prints a
    checksum that is the model's; a console's may differ until fog has been measured.
  - Two new vector-unit programs, `mesh_fog.vsm` and `mesh_lit_fog.vsm`, with their
    Rust references (`ps2_gs::vu1::reference_fog`, `reference_lit_fog`), which is what
    PC and web run. **The programs are sources only**: written without an assembler,
    not assembled, not loaded. Counted by hand they take 73 and 85 cycles a triangle
    (70 and 82 without fog). Until they are assembled and found equal to their
    references in `vu1test` on a console, a console draws fogged and scrolling meshes
    on the main CPU, which works with today's programs but is several times slower.
    `console-todo/fog.md` lists the steps.
  - A game without `Fog` and `UvScroll` runs the code it ran before: the five
    reference checksums and the existing programs (`mesh.bin`, `mesh_lit.bin`) are
    unchanged.
- **A whole small game, `examples/gleamway`** (33 checks; not run on a console yet:
  it passes on a PC and on the web and compiles for the console). Two levels, a title
  menu, options kept by `SettingsPlugin`, a save slot written by the autosave, a
  character on a follow camera, a gate whose collision is replaced, a level change
  behind a fade and a loading screen, a pause menu, sounds in groups, a `SoundEmitter`
  and a crossfade. Written from the book alone, as a test of the book; when no
  controller is plugged in, a `Recording` plays the whole game and the checks watch
  it. [A whole small game](docs/showcase.md) is the tour of it. Its disc ID is
  `SLUS_990.30`.
- **More for models.** Not run on a console yet: everything here passes on a PC and on
  the web and compiles for the console. A new example, `extras` (19 checks), and a new
  guide, [More for models](docs/models.md). Each part is a component that brings its
  own code: a game that uses none of them is the size it was.
  - `Billboard`: a picture in the 3D world that faces the camera, fully or upright
    (`.standing()`), cut out or soft, hidden by what is in front of it; shows a
    `SpriteAnimation`'s frames if the entity has one. Drawn as one sprite of the
    graphics chip (five register writes) rather than two triangles through the vector
    unit. `FrameStats::billboards`.
  - `Lod`: up to three coarser meshes by distance, with hysteresis so that nothing
    flickers at the edge. From Blender by name with no change to the file format:
    `Rock_LOD1` beside `Rock`, the distance in a custom property `LodDistance`; the
    system `lods_from_names` (or `Scenes::apply_lods`) sets it up.
    `FrameStats::lod_reduced`.
  - `AnimationBlend`: a second animation mixed into the player's, held at a weight
    (`hold`) or faded in over a time until it has taken over (`cross_fade`), optionally
    kept in step with the first.
  - `AnimationEvents` and the `AnimationEvent` message: named moments in an animation.
    From Blender as custom properties `Event.<animation>.<name>` (pose markers are not
    exported by Blender's glTF exporter), or from code with
    `Scenes::add_animation_event`. Scene files gain an optional list of events at their
    end; a file without events is byte for byte what it was, and the version is still 3.
  - `BoneAttachment`: an entity made the child of a bone by its Blender name.
  - `Instances`: many copies of a mesh from one entity with a fixed capacity, each
    culled on its own. `Mesh::repeated`: many copies as one mesh, for scenery that
    never moves. `Scenes::mesh_named`. Measured on a PC only (500 crates): as entities
    417 µs of queueing for 593 meshes, as `Instances` 397 µs, as one mesh 105 µs for 94
    meshes. `Instances` saves the entities, not the per-copy hand-off.
    `FrameStats::instances`.
  - Not done: more than two bones per corner. It cannot be had without slowing every
    boned mesh; what it takes is written in the guide.
- **Saves and settings.** Not run on a console yet: everything here passes on a PC and
  on the web and compiles for the console. A new example, `slots` (21 checks), and
  [Saves](docs/saves.md) rewritten as five steps.
  - `SaveWriter` and `SaveReader`: a save's fields (`u8`, `u16`, `u32`, `i32`, `f32`,
    `bool`, `str`, `bytes`) written and read in order behind a tag, a version and a
    CRC-32. A short, changed or foreign save is `SaveError::Damaged`, never a panic.
    The reader says which version wrote the save, so a game can still read older ones.
    `SaveData` is the trait for a type that does both; `Saves::store_data` and
    `load_data` take and return the type. No `serde`: measured, it would cost 7 KB on
    the web build, but it brings no tag, version or checksum.
  - Save slots: `Saves::store_slot`, `load_slot`, `delete_slot`, `slot`, `slots` (a
    list of `Slot::Empty`, `Used(SlotInfo)` or `Damaged`) and `newest_slot`. A slot
    carries a summary the game words and a stamp the game supplies (seconds played);
    there is no date yet.
  - `Saves::delete` and `Saves::list`.
  - `Saves::free_space`, and three new errors that `store` reports before it writes
    anything: `SaveError::NoCard` now means just that, `NotFormatted` and `CardFull`
    are new, as is `Damaged`. `SaveError` implements `Display`.
    `Saves::pretend_card` makes any platform behave as if the card were missing,
    unformatted or nearly full.
  - `AutosavePlugin` with `Autosave`: a requested save is written a few frames after
    its notice came on, the notice stays a moment afterwards, and writes keep an
    interval. `SaveNotice` beside a `Text` shows the words by itself; the `Autosaved`
    message carries each result.
  - `SettingsPlugin::<T>`: a resource of settings read from its own save before
    `Startup` and stored again once it has stopped changing; `SettingsFile<T>` says
    how that went.
  - `ps2_rt::fs::list` and `fs::remove` on all three platforms.
  - `examples/launches` uses `SaveData` and `Autosave`; it still loads the save its
    earlier version wrote by hand.
- **Cameras** (not run on a console yet: PC and web checks pass, and it compiles for
  the console). A new page, [Cameras](docs/camera.md), and an example, `cameras` (20
  checks).
  - `FollowCamera`: third person, behind and above a target; eases to its place, can be
    swung round by a controller's right stick, stands on the side it is on, behind the
    target's back or on a fixed side (`Swing`), looks ahead of the target, and with a
    level's collision comes forward to this side of a wall (`Collision::segment`) and
    eases back out.
  - `FixedCamera` (stays put, turns to a target), `RailCamera` (slides along up to
    eight points to the place nearest the target) and `FirstPerson` (yaw and pitch
    from the right stick, with limits).
  - `CameraShake`: trauma that fades; the picture moves by its square. Worked out from
    the time with integer arithmetic, the same on every platform. It changes what is
    drawn, not the camera's `Transform`.
  - `CameraPriority`: with several cameras, the highest number is drawn from.
    `CameraBlend`: the view glides to a camera that takes over (place, direction,
    field of view) along an `Ease`.
  - `View`, a resource: the viewpoint the last frame was drawn from.
    `world_to_screen(point) -> Option<Vec2>` gives a point of the world in the 2D
    coordinates of `Quad`, `Sprite` and `Text`; `screen_to_ray(point)` gives the line
    into the world behind a point of the screen. The renderer draws from the same
    matrix; the example reads the picture back to check that a marker lands on its mesh.
  - `Scenes::add_collision` and `Scenes::set_collision`: collision built in code gets a
    `SceneId`, so a follow camera (and blob shadows) can use it.
  - The code for each camera kind is only part of a game that uses it (`jobs`, with a
    second list that runs after transforms have been passed down).
  - `examples/scene`, `examples/hopper`, the starter from `./x new` and the tutorial's
    game use `FollowCamera` instead of a system of their own; their checks are
    unchanged. `rally` keeps its own (it glides by a share per frame and reads the
    car's heading from the game's state) and so does `bumps` (its checks count what
    its own camera does).
- **Menus and HUDs: `UiPlugin`.** Not run on a console yet: everything here passes on
  a PC and on the web and compiles for the console. A plugin of its own beside
  `Ps2Plugin`, so a game that does not add it carries none of it. A new page,
  [Menus, HUDs and screens](docs/ui.md), and an example, `screens` (19 checks).
  - `Menu` and `MenuItem`: a menu is an entity and its items are its children: buttons,
    toggles and sliders, in a list or a grid, with a focus moved by the d-pad or the
    left stick (it wraps or stops; a held direction repeats after a delay) and lists
    that scroll when they are longer than their box. The plugin writes the items' text
    (`VOLUME < 7 >`, `* PLAY *`) only when it changes. `MenuChosen`, `MenuChanged` and
    `MenuBack` are sent before the game's `Update`.
  - `UiInput`: ✕ confirms, △ or ○ goes back; other buttons can be set, or three
    `Actions` named (`UiActions`) so that the player can rebind them.
  - `NineSlice`: a panel of any size from a small picture, or from a region of a
    sheet, with corners that keep their size. `Bar`: a meter filled from the left.
    Both are drawn with ordinary child sprites and quads.
  - `Anchor` and `SafeArea`: an entity kept at an edge, a corner or the centre of the
    screen, lined up by its own edge, inside the part of the picture a tube TV shows
    (32 and 24 pixels kept clear by default), on PAL and NTSC without coordinates
    worked out by hand.
  - `Fade`: the screen fades to a colour and back, with `FadeCovered` at the moment
    the screen behind can be swapped and `FadeFinished` at the end. Rectangles cannot
    be translucent on the graphics chip, so the fade is a tinted sprite of a small
    white texture; nothing about how existing pictures are drawn changed.
  - `TextBox`: text typed out letter by letter at a speed, wrapped by its `TextStyle`,
    in pages, with a blinking prompt; `TextBoxFinished` when the last page is
    dismissed.
  - The pause pattern is documented, not built in: a `bevy_state` state for the game's
    systems and `Time<Virtual>::pause()` for the clock, while the kit runs on
    `Time<Real>`. `bevy_state` stays a dependency of the games that use it.
  - A game without `UiPlugin` grew by 6 KB on the web build (`quads`, 2912 to
    2918 KB) and runs no new systems; `screens` is 4012 KB there.
  - `examples/menu` uses the kit's menus in place of its own cursor, highlight and
    stick handling; its six checks are unchanged.
- **Levels and loading.** Not run on a console yet: everything here passes on a PC and
  on the web and compiles for the console. A new page,
  [Levels and loading](docs/levels.md), and an example, `levels` (20 checks).
  - Unloading. `Scenes::mark` notes what is loaded and `Scenes::unload_since(mark, ..)`
    unloads everything loaded after it: scenes with their collision and animations,
    meshes with what was prepared for the vector unit, textures, fonts, and the video
    memory they took. `Display` and `Meshes` have `mark` and `unload_since` of their
    own. It is all-or-nothing since a mark because video memory is a stack
    (`Screen::texture_mark`, `Screen::free_textures_since` in `ps2-gs`).
  - Ids that do not dangle. A `SceneId`, `MeshId`, `TextureId` or `FontId` of something
    unloaded is stale: what uses it is not drawn (text falls back to the built-in font),
    `Scenes` answers `None`, and the id never names anything loaded later. A game that
    never unloads does the same single lookup per mesh as before.
  - `Levels`: `switch_to(name)` despawns and unloads the level in play and loads the
    next one a part each frame; `progress()` for a loading screen, `scene()`, `root()`,
    `just_loaded()`, `with_prop(name)`, `unload()`, `error()`.
  - `Loading`: a scene loaded a part at a time (64 KB of a file, one texture, about 2000
    triangles, a level's collision), with `step` and `progress`. One slow read still
    stops the picture: files are read on the main thread.
  - Entities of an unloaded scene are despawned by the plugin: every entity with the
    `AnimationPlayer` of a scene that is gone, and its children.
  - Markers and templates: `Scenes::object_named`, `entity_named`, `marker`, `markers`
    (by the start of a name: `Crate`, `Crate.001`, ...), `spawn_points`, `spawn_point`
    (a `SpawnPoint` property's text names it), `load_prop` and `spawn_prop` (one more
    copy of `PROP_<name>` at a place; copies share meshes and textures). Names are
    found in a sorted list made at load.
  - `Display::has_texture`, `Meshes::len`, `Scenes::is_loaded`, `Scenes::len`;
    `ps2_rt::fs::File::size`.
- **Time, tweens and random numbers.** Not run on a console yet: everything here
  passes on a PC and on the web and compiles for the console.
  - `Delay` (counts down once) and `Cooldown` (the wait between two uses, with
    `trigger()`): components built on Bevy's `Timer` that the plugin ticks.
  - `Tween`: a component that takes a `Transform`'s translation, rotation or scale, a
    colour (`Quad`, `Text`, `Mesh3d`, a `Sprite`'s tint), an opacity (`Sprite`,
    `Mesh3d`) or a plain `f32` from one state to another. Easing curves are Bevy's
    (`bevy_curve::EaseFunction`, exported as `Ease`); up to four steps in a sequence
    (`then`, `wait`); `Repeat::Once`, `Loop` or `PingPong`; `finished()` and
    `just_finished()`. A tween is a fixed size and nothing is allocated per frame.
  - `Rng`: a seeded random number generator as a resource (xorshift32), with `below`,
    `range`, `chance`, `choose` and `shuffle`; the same numbers on every platform.
  - The code for each of these is only part of a game that uses it: a component's
    first use puts its work on a list (`jobs`), instead of a system in every game. A
    game that uses none grew by 22 KB on the web build (`quads`, 2.74 to 2.76 MB) and
    runs one more system, which finds an empty list.
  - A new example, `tweens` (21 checks on PC and web), and a new page,
    [Time, tweens and random numbers](docs/time.md), which also says how Bevy's `Time`,
    `Timer`, `FixedUpdate` and delayed commands behave here; the example checks them.
  - A new dependency, `bevy_curve` 0.20 (with `itertools`, `either`, `approx` and
    `num-traits`), for the easing curves: they moved out of `bevy_math` in Bevy 0.20.
- **Collision and movement** (not run on a console yet: PC and web checks pass, and
  it compiles for the console). A new page,
  [Collision and movement](docs/collision.md), and an example, `bumps` (19 checks).
  - `Collision::ray` and `Collision::segment`: the first surface a line meets in a
    level, as a `Hit` (distance, point, direction). Only the lookup cells the line
    crosses are searched.
  - `Collision::from_triangles`: collision for a level built in code.
  - `Collider`: a ball or a box on an entity, with `layers` and `mask`. Once a frame
    the pairs that overlap are listed in the `Overlaps` resource (256 pairs, fixed;
    `dropped()` says when that was too few), and `OverlapStarted` / `OverlapEnded`
    messages say when a pair begins and ends. Colliders are sorted along x and swept:
    200 spread over a level take 11 µs on a PC, expected 0.2 to 0.5 ms on a console.
  - Trigger volumes from Blender: an object with a `Trigger` custom property arrives
    as a `Collider` that is a trigger, as large as the object (an empty: one metre
    each way times its scale; a mesh: the box around it) and is not drawn. `Layers`
    and `Mask` properties set its layers. No change to the scene file format.
  - `Character`: a controller that walks an entity over a `Collision` with wall
    sliding, a step height, a slope limit, gravity, jumping and "on the ground".
- **2D for whole games.** All of it is opt-in (a game that adds none of it draws the
  same picture as before: `sprites`, `pictures`, `quads` and `cubes` keep their
  checksums), allocates nothing per frame, and is described step by step on a new page,
  [2D games](docs/2d.md). **Checked on PC and web only; not run on a console yet.**
  - `Flip` mirrors a sprite left-right and/or top-bottom, exact to the texel at 1 to 8
    times its size.
  - `SpriteSheet` names the frames of a grid in a texture by number; `SpriteAnimation`
    plays a run or a list of them (loop, once, ping-pong; speed, pause) and sends
    `SpriteAnimationFinished` when a once-animation ends.
  - `TileMap`: a level as a grid of tiles from one texture, read from comma-separated
    text (the layer data of a Tiled `.tmx`) or made in code; solid tiles with
    `tile_at`, `solid_at` and `blocked` for collision. Only the tiles on screen are
    sent, as one run of sprites (4 register writes a tile instead of 7).
  - `Camera2d` (resource) scrolls everything 2D; `Parallax` (component) makes an entity
    follow it partly or not at all (`Parallax::FIXED` for a HUD).
  - `TextStyle`: left, centre and right alignment, top, centre and bottom, word wrap in
    a width, a shadow, an outline; `Display::measure_text`. Fonts from a picture with
    small letters and widths per character: `Display::load_font_image`, `load_font`,
    `TextStyle::font`.
  - A 2D entity with a parent follows it (it is placed by its `GlobalTransform`).
  - `FrameStats::tiles`; in `ps2-gs`, `Screen::sprites_begin` and `sprites_add`.
  - A new example, `tiles` (Tile Trot): a side-scrolling scene with 29 checks, among
    them mirrors compared pixel by pixel. `forage` moves its beetle's legs with a
    `SpriteAnimation`.
- **More video memory on a PC and on the web, when asked.** `PS2_VRAM_MB=8 ./x pc game
  --run`, or `?vram=8` in the page's address, gives the software graphics chip 4 to 64 MB
  instead of a PS2's 4, for trying textures a PS2 could not hold. The run says so in a
  line when it starts, `Display::free_texture_kb()` reports the larger space and the new
  `Display::video_memory_kb()` the size in force; the extra memory does not count
  against the heap limit. A real chip's registers address exactly 4 MB, so a texture
  past them is named with bits only the software model reads: an experiment, not a
  console. With nothing set, packets, pictures and checksums are unchanged, and the
  console build is untouched. New example `bigvram`. Checked on PC and web; there is
  nothing of it to run on a console but the default.
- **A game's own memory sizes.** `ram_mb = 64` and `vram_mb = 8` under
  `[package.metadata.ps2]` in a game's `Cargo.toml`: `./x pc` starts the game with them
  (the environment wins), `./x web` hands them to the page (`?ram=` and `?vram=` win)
  and to the test runner, which now also reads `PS2_RAM_MB` and `PS2_VRAM_MB`. `./x ps2`
  ignores them and says so.
- **More of sound.** None of this has been run on a console yet; it passes on PC and
  web. Guide: [Sound and music](docs/audio.md). Example `echoes` (18 checks).
  - **Volume controls**: every sound belongs to a `Group` (effects, music, voice) and
    `Volumes` holds a control per group and a master, 0 to 255: `Audio::volumes`,
    `Audio::set_volumes`. Folded into each voice's volume once per frame, nothing per
    sample.
  - **Fades**: `Audio::fade_out(voice, millis)` lets a sound die away and frees its
    voice, `fade_in` and `Playback::fade_in` bring one in.
    `Audio::crossfade_music(name, repeat, millis)` fades new music in while the old
    fades out (two files are read for that long), `fade_out_music`, `music_fading`.
  - **Sounds in the world**: a `SoundEmitter` on an entity is heard by distance and
    from its side, relative to the `SoundListener` (or the 3D camera, or the middle of
    the screen).
  - **Two speakers**: `Playback::pan`, `Audio::set_pan`, `Audio::levels`. A frame in
    which no sound is off the middle is still mixed for one speaker by the code that
    was there before, sample for sample (a test holds it to that); other frames are
    mixed for two. The console's driver is asked for two channels at the first such
    frame; the PC's sound device and `PS2_AUDIO_DUMP` take both forms (the dump keeps
    one channel until the first stereo frame); the web page asks a new export,
    `ps2_audio_pairs`, for a stereo frame's two sides (the `ps2_audio` import means
    what it did, so an older page plays a newer game, on one channel).
  - `Audio::play_with(sound, Playback { .. })`, `Audio::stop_all`, `Audio::playing`,
    and a `priority` per sound that decides who gives way when all voices are busy.
  - In `ps2-audio`: `Mixer::mix_stereo`, `Mixer::play_with`, `Mixer::volumes`,
    `Music::fade_in`/`fade_out`/`mix_into_stereo`, `Output::queue_stereo`.
- **A game in a repository of its own.** `./x new <path>` creates a game in a folder
  anywhere on the disk, with its own `Cargo.toml`, `Cargo.lock`, `target/`, `.gitignore`,
  `README.md` and a small `./x` that hands over to the engine's; `./x <platform> <path>`
  builds, runs and tests it on all three platforms. The game names the engine by git
  tag; the build takes the crates, the tools and the Rust toolchain from one engine
  checkout (`BEVY_PS2_HOME`, the `./x` that was called, or the tag fetched into
  `~/.cache/bevy-ps2/`), and writes nothing there. A new page,
  [A game in its own repository](docs/own-repository.md). Run on PC and web; the console
  build of such a game is built in CI but has not been started on a console yet.
- `./x ps2` says in a sentence when Docker or the toolchain image is missing, before
  it compiles anything.
- **The PC build in a window.** `./x pc <game> --run` opens a window that shows the
  game at a TV's 4:3 shape (resizable, nearest-neighbour scaling, black bars), plays
  its sound through the default sound device and takes the keyboard as the controller
  in port 1, with the same keys as the web page (a test keeps the two tables equal).
  Escape or closing the window ends the program. On macOS and Linux; Linux needs the
  X11, Wayland and ALSA development packages (see Getting started). It is the new
  `window` feature of `bevy_ps2` (the crates `minifb` and `cpal`, dependencies of a PC
  build only): `--test` and a plain build leave it out, so tests open no window and
  touch no sound device, and console and web builds compile nothing new.
- `PS2_WINDOW_FRAMES=<n>` closes the window after n frames; whenever it closes, a line
  says how many frames were shown and how much sound went to the device.
  `PS2_DUMP_FRAME=<n>` makes `PS2_DUMP` write only the n-th frame.
- `bevy_ps2::desktop::install()`, for PC programs without `Ps2Plugin` (`examples/gamepad`
  uses it, and so paces its frames and gets the window too).
- `ps2_rt::platform::on_main_thread`, `game_running` and `at_exit`, and
  `ps2_rt::heap::uncounted_thread` (PC only): how a window takes over the program's
  first thread while the game runs on its own, without its memory counting as the game's.
  `ps2_audio::set_device` (PC only): where a sound device takes the mixed samples.
- **More of the controller.** None of this has been run on a console yet; it passes
  on PC and web. Guide: [Input](docs/input.md).
  - **A second controller**: port 2 is a second Bevy `Gamepad`, with its own
    connection events. Every gamepad entity has a `Port` (`Port::ONE`, `Port::TWO`).
    In a browser a second gamepad is port 2.
  - **Rumble** through Bevy's `GamepadRumbleRequest`: the large motor by strength, the
    small one on or off. It ends when its time is up, when the controller is pulled
    out, and when the game ends in any way. In a browser it goes to a gamepad that
    can vibrate.
  - **Pressure-sensitive buttons** of a DualShock 2, on request
    (`Controllers::enable_pressure`), as `Gamepad::get(button)` from 0 to 1.
  - **A dead zone** for the sticks, per port: `Controllers::set_dead_zone` with a
    `DeadZone`. Off at the start.
  - **An action map**: `Actions`, `Action`, `Binding`, `ActionMap`. A game binds named
    actions to buttons, sticks and d-pad directions, reads `pressed`, `just_pressed`,
    `value` and `axis` per player, and can change bindings while it runs. Fixed size,
    no allocation.
  - **Recorded input**: a `Recording` is written in code (`hold`, `stick`, `wait`,
    `unplugged`), taken from a controller (`Controllers::record`) or read from a file,
    and played in place of a controller (`Controllers::play`), per port, the same on
    every run. For tests, in place of a script written into the game.
  - Example `players` (15 checks): two squares on two controllers through an action
    map, with rumble and a button swapped while playing, driven by two recordings.
  - `ps2-pad`: `Pad::set_rumble`, `Pad::rumble`, `stop_rumble`, `Pad::enable_pressure`,
    `Pad::read_all`, `PRESSURE_ORDER`, `Buttons | Buttons`; on PC and web
    `host::set_port`, `host::rumble` and the page's `ps2_set_pad2` and
    `ps2_pad_rumble`. `ps2-sys`: the pad library's motor and pressure functions.
  - `ps2_rt::platform::on_exit`: something to do when the program ends, also by a
    panic.
- `requirements.txt` for the Python package the asset tools need (Pillow), and a
  section in Getting started on installing it in a virtual environment, which macOS
  and recent Linux systems require. `.venv/` and `venv/` are ignored by git.

- **`bevy_ps2::small_app()`**: Bevy's `App` without its list of reflected types, 400 KB
  less of program than `App::new()`. For a game near the console's 4 MiB; `gleamway`
  uses it, and with the change above is under the budget again. See the [reference](docs/reference.md#small_app).
- **A size guard.** `tools/size-guard.py` fails when `hello` (no Bevy), `quads` (the
  smallest game with the plugin) or `rally` (a 3D game) is larger than its recorded
  size by more than its margin; which of the three grew says where to look. CI runs
  it for the web's sizes and for the console's. It is a check
  beside the 4 MiB budget, which is unchanged. See
  [Testing](docs/testing.md#the-size-guard).

### Research (nothing here is offered to games)
- **Bilinear filtering: prepared for its measurement, not measured, not offered.**
  The rule for the graphics chip is that its arithmetic is measured on a console
  before the software model draws with it; there was no console for this work, so
  only what comes before the console was built.
  - `examples/bilin`, a measuring program: 51 probes in eight families (which texels
    and where the sample point sits, the weights' width, rounding and order, the
    edges, a palette texture, alpha with the alpha test and blending, which of TEX1's
    filters counts, the corner colour). Each probe is drawn twice, smoothed from a
    tiny texture and unsmoothed from a texture that says where its texels are, so a
    dump holds the chip's own coordinate for every pixel. 3 checks on a PC, where it
    only shows that program and model agree. No checksum is kept as a reference.
  - `tools/fit-bilinear.py`: reads a console's dumps, tries every combination of the
    uncertain choices and says which reproduce each family with no pixel differing,
    or shows the pixels that differ.
  - The software chip has a candidate for smooth sampling
    (`crates/ps2-softgs/src/bilinear.rs`), from open-source descriptions of the chip,
    **not measured on a console**. It runs only when TEX1 asks for it, which nothing
    in `ps2-gs` or `bevy_ps2` does: no component, material or Blender property turns
    it on, and every picture a game draws is what it was.

### Changed
- **The keys are new** (see Added): before, the arrows or W A S D were the d-pad,
  Z X C V were ✕ ○ □ △, right Shift was SELECT, there were no sticks, no L2, R2, L3 or
  R3, and the mouse did nothing. Now Space is ✕ and W A S D are the left stick. In the
  PC's window Escape first gives the mouse back and closes the window only when the
  mouse is free.
- The web page shows the picture and the game's output together without scrolling: side
  by side in a wide window, the output below the picture in a narrow one, scrolling by
  itself. The line with the keys has its own place above the output.
- `docker/Dockerfile` names the `ps2dev/ps2dev` image by its digest (that of `latest` on
  2026-12-19) instead of `latest`, so every build of the toolchain image has the same
  PS2SDK. [Troubleshooting](docs/troubleshooting.md) says how to move to a newer one.
  Not built here; the first build with it is the console machine's.
- **`SaveError` has three more variants** (`NotFormatted`, `CardFull`, `Damaged`): a
  `match` on it that names every variant needs them. `Saves::store` asks the memory
  card for its state before writing (one more round trip to the card's driver), and a
  console program that uses `Saves` now links PS2SDK's `libmc`. Not run on a console
  yet: `examples/saves` passed there before this change and has to be run again.
- **The web page deletes and lists saves** (`web/ps2.js`, `web/index.html`): storing
  nothing under a name removes the item, and the page tells the game at the start what
  is in storage. No function was added that a game imports, so a page with the older
  `ps2.js` still loads newer games (there a deleted save leaves an empty item, which
  reads as missing). The web can no longer hold an empty save.
- With several `Camera3d`s and no `CameraPriority`, the camera that was made first is
  the one drawn from. It used to be "the first one found", which for cameras made in
  the same frame was not the same camera on every platform.
- A 2D entity (quad, sprite, text) that has a parent is drawn where the parent puts it;
  before, 2D ignored parents. No example had such an entity.
- `ps2_audio::Device` (PC only) has a third function, `queue_stereo`, for frames mixed
  for two speakers.
- CI runs on every branch that is pushed, not only on main and pull requests.
- The plugin opens both controller ports, and gives each gamepad entity settings that
  pass Bevy's own input filter: every step of a stick arrives (Bevy dropped changes
  under 0.01, more than one step of a PS2 stick), and a button is pressed when the
  controller says so. A gamepad's entity now stays, without its `Gamepad`, while the
  controller is out, and is used again when it comes back.
- On the console a controller that is busy with a request (a change of mode) keeps
  reporting its last state instead of looking unplugged for those frames. Not yet run
  on a console.
- `examples/forage` and `examples/sparks` take their random numbers from the engine's
  `Rng` instead of a generator of their own. The numbers are the same ones (the same
  algorithm and seeds), and their checks pass unchanged on a PC; not run on a console.
- `examples/hopper`, `examples/scene` and the starter from `./x new` move their player
  with `Character` instead of code of their own. Their checks are unchanged and pass
  (12 and 18). What differs in play: in `scene` and the starter the player now falls
  off a ledge instead of walking on at the same height, steps onto ledges up to 0.3 m,
  and is put back at the start after a fall off the level; in `hopper` a step down of
  up to 0.3 m no longer leaves the ground. Not run on a console again yet.
- `Collision::push_out` looks at every lookup cell the ball reaches, not only the one
  its middle is in: a wall just across a cell's edge is felt as soon as it is touched.

### Fixed
- **A game has code only for what it uses.** Each of the features above had added its
  systems to `Ps2Plugin`, and a system is in the program whether or not it ever has
  work: every Bevy game had become about 600 KiB larger on the console (`quads` from
  2316 to 2922 KiB), and `gleamway`, at 4324 KiB, was over the 4 MiB a program may
  take. The plugin now registers only what every game needs. A feature's work is put
  on a list of jobs when the game first uses it: when the first entity gets the
  component, or at the first call of `Levels::switch_to`, `Actions::bind` or
  `Scenes::unload_since`. The renderer draws optional things from lists those jobs
  fill, and no longer asks for their components. The code of `quads` is 2,080,788
  bytes, from 2,660,020 (2,063,628 in 0.10.1); `rally` 2,560,532 from 2,837,876. As
  linked programs: `quads` 2349 KiB, `rally` 2825, `menu` 3009, `gleamway` 3709.
  Nothing a game shows has changed, and no type or method was removed. Two things
  moved in the frame: the lists the renderer draws from are filled in `PostUpdate`
  after transforms, so a system in `Last` that changes a `TileMap`, `TextStyle`,
  `Fog`, `Sky`, `BlobShadow` or `PointLight` is seen a frame later; and sound in space
  is placed there too, no longer between drawing and playing. Not run or timed on a
  console yet:
  [console-todo/program-size.md](console-todo/program-size.md). See
  [Performance](docs/performance.md#what-a-game-pays-for-what-it-does-not-use).
- `./x new` works on macOS (it used a `sed` option that only GNU sed has).
- `./x` with a misspelt game name listed `README.md` among the games.
- The mesh loop of a console build has the shape it had in 0.10.0. Since blob shadows,
  the code that cuts a triangle at the edge of the view and the code that hands a
  triangle to the graphics chip had two callers, and the compiler no longer built them
  into the loop: every triangle on the CPU path then paid to set up a call for each of
  the six cutting planes, crossed or not (36 instructions a plane where there were 9).
  Both are built in again; shadows go through functions of their own. The pictures are
  the same. Not timed on a console yet: this is expected to take back most of the
  0.1 ms that the CPU path of Pebble Rally lost in 0.10.1.

### Documentation
- [Testing](docs/testing.md#checking-the-picture) says why a checksum of something
  animated differs from run to run (Bevy's `Time` reads a clock inside the frame) and
  how a program steps the clock itself; [Three platforms](docs/PLATFORMS.md) no longer
  says the game clock of a PC advances by exactly one frame.

## [0.10.1] - 2026-12-18

### Documentation
- A guide, [Light, shadows and sky](docs/lighting.md): what to add to a game for baked
  light, coloured lights, blob shadows and a sky, with a snippet for each.

### Added (a better picture for free)
- **Baked light.** A level whose light is painted or baked into vertex colours in
  Blender is shown exactly as painted, with its texture multiplied in and no light
  worked out at run time. The rule for the artist is one node: an **Emission** shader
  instead of the Principled BSDF (a colour plugged straight into the material's output
  does the same). The converter writes such a material as unlit with the emission's
  colour and texture; before, it came out black. `Mesh3d::unlit` already existed and is
  what it sets; meshes with vertex colours and a Principled BSDF are lit on top of their
  colours, as before. Guide: [docs/BLENDER.md](docs/lighting.md#in-blender-an-emission-material).
- **Coloured lights for what moves**: `Sun` (a component: colour, brightness, shining
  along its entity's −z; up to three are used) and `Ambient` (a resource: one colour
  from the sky above, one from the ground below). Inserting `Ambient` switches lit
  meshes from the one white `Light` to the coloured lights. A scene's sun lights arrive
  as `Sun` entities with Blender's colour and strength. Without an `Ambient` nothing
  changes: the same pictures, checksums and speed.
- A **second program on the vector unit** (`vu/mesh_lit.vsm`) does the coloured
  lighting: 82 cycles a triangle. The first (70 cycles) is unchanged and still runs
  every mesh of a game without coloured lights, and every baked mesh. `vu1test` compares
  both programs' output with their Rust references bit for bit on a console.
- **Blob shadows**: `BlobShadow` puts a soft dark patch under an entity, on the floor
  found with `Collision::ground` in the loaded levels (or at a given height), tilted
  with the floor and fainter with height. It is drawn with the blend the graphics chip
  already had (black mixed over the picture), so nothing new had to be modelled.
- **A sky backdrop**: the `Sky` resource fills the background with one colour overhead,
  one at the horizon and one below it, and keeps them on the horizon as the camera
  pitches. A dozen shaded triangles drawn before everything else.
- `examples/dusk`: a yard from Blender with all of these, 23 checks. Verified on a console
  (4.5 ms a frame for 1108 triangles): the painted colours read back exactly, and the
  sky, the walls, the lit balls and the shadow on the platform are the same picture,
  pixel for pixel, as on a PC. The textured paving differs by one or two steps of
  colour, as textured meshes did before.
- Games that do not use any of this draw the same pictures as before (the reference
  checksums of `quads`, `sprites`, `pictures`, `cubes`, `triangle` and `models` are
  unchanged on a console) at close to the same speed: Pebble Rally 6.45 to 6.6 ms a
  frame, the walk-around 3.3 ms as before. The vector unit's first program is
  untouched; the difference is on the main CPU.

### Changed
- `ps2_gs::vu1::Setup` has a new field, `lights` (`None` for the one white light):
  code that builds a `Setup` by hand needs to add it. `Batch::lit`, `Batch::expected`,
  `reference_lit` and `LIT_OUTPUT` are new beside it.
- The converter reads a sun's strength in either of the glTF exporter's lighting modes
  (lux or Blender's own number).
- The scene file's light entry now holds the sun's colour as the screen shows it and its
  strength with Blender's 1.0 as full brightness (it held glTF's raw numbers, which
  nothing read).
- **Textured triangles pick their texels the way the console does, on PC and web.** The
  graphics chip's arithmetic was measured on a console (`examples/texels`, 32 pictures
  and 14 further probe sets) and is reproduced in the software chip: one exponent for the
  triangle's coordinates, gradients of 10 fraction bits, and a divider that reads a
  17-bit reciprocal from a table. The 32 pictures, 73,000 pixels off before, are now
  identical when the software chip is given the console's inputs. Still open: the last
  bit of a gradient in about one triangle in twenty, and depth. `models` on a PC changes
  its checksum (0x39a24622 to 0xc157b564) and still differs from the console's.
- `examples/texels` can draw probe triangles described by a file (`probes.bin`), for
  questions put to a console without rebuilding.

## [0.10.0] - 2026-12-18

### Fixed
- `Collision::ground` took the underside of a roof or a bridge for a floor: only
  surfaces that face up count now.
- On a PC, memory counted from several threads at once (as `cargo test` does) could go
  wrong and stop the program.
- `./x … --iso` gave every game the ID `SLUS_990.10`: a game now names its own under
  `[package.metadata.ps2]` in its `Cargo.toml`.

### Added (the repository as a product)
- **Ten new examples**, each with its own checks. All ten pass on a PC and under Node
  (WebAssembly) and on a real PlayStation 2 (PAL), where their frames take 2.2 to
  5.0 ms of work.
  - `bricks` (Lantern Wall): a bat-and-ball game of quads, text and generated sounds.
  - `forage` (Dew Run): a top-down collecting game with animation frames from a sprite
    sheet drawn in code, a score and a clock.
  - `hopper` (Pond Hop): a 3D platform game on `Collision::ground` and `push_out`, with
    `SpawnPoint`, `Rotate`, pick-ups from `PropSpawn` and a level restart.
  - `gallery`: five props from one `.blend` on a turning stand (vertex colours, a
    texture, several materials, see-through glass, a cut-out), loaded and swapped by hand.
  - `puppet`: a fish of 200 triangles on a five-bone armature with three animations.
  - `menu`: a title screen, options, a game and a pause screen as Bevy states. It adds
    the `bevy_state` crate (without `std` or reflection) to that example only.
  - `jukebox`: tones, a looped voice with its pitch bent, a tune sequenced in code, music
    from a file, and a level meter.
  - `launches`: a save that counts how often the program was started, laid out by hand.
  - `sparks`: a particle fountain of 40 to 400 small quads.
  - `stress`: a 3D load test that reports `FrameStats::profile` for grids of 16 to 256
    meshes.
- **Documentation as a small book** in `docs/` ([index](docs/README.md)): getting
  started, a first-game tutorial whose finished code is compiled and checked in CI, a
  fuller Blender guide (exporter settings step by step, animations, bones, the messages
  the tools print, common mistakes), a reference for every `bevy_ps2` type, and pages on
  input, sound, saves, assets, testing, disc images, performance and troubleshooting.
- **CI** (GitHub Actions): formatting, clippy and unit tests; every example's checks on
  PC and in WebAssembly; a build of every PS2 program with its size and instruction
  checks, kept as an artifact; the API documentation; a release workflow for version
  tags. Tests on a PlayStation 2 stay a manual step before a release. The workflows have
  not run yet at the time of writing.
- `tools/matrix <pc|web|ps2>` runs one platform's column of the test matrix for every
  example; `tools/check-docs.py` finds dead links and types missing from the reference.
- **THIRD_PARTY.md**: everything a built game contains besides its own code, with
  licences, and what to ship or mention when releasing a game.
- Issue and pull-request templates, a security policy, a code of conduct, `.editorconfig`,
  `.gitattributes`; `repository`, `keywords` and `categories` in the manifests; `clippy`
  in the pinned toolchain.

### Changed (the repository as a product)
- `.gitignore` now ignores everything in `games/` except its README: games made with
  `./x new` belong in a repository of their own (or remove the two lines in a fork).
- NOTICE.md names the two LGPL libraries that are linked into PS2 programs (`libaudsrv`
  in every `Ps2Plugin` game, not only in games that play sound; pthread-embedded in
  every program).

### Added
- **The Blender game layout.** A game keeps its Blender files in `art/` and their exports
  in `assets/`, one `.glb` per collection, sorted by the collection's prefix: `LVL_` into
  `levels/`, `COL_` into `collision/`, `PROP_` into `props/`, `CH_` into `characters/`.
  `Scenes::load_level("Island")` loads `LVL_Island` with `COL_Island`.
- **Behaviour from custom properties.** Properties set on objects in Blender arrive with
  them: `SpawnPoint`, `Rotate`, `ColliderMarker` and `PropSpawn` become components, and
  every property is readable through `Properties` and `Scenes::objects`.
- **Collision.** A level's `COL_` collection and its `ColliderMarker` objects are never
  drawn; `Collision::ground` and `Collision::push_out` answer what walking needs.
- **Bones.** A mesh with an armature in Blender arrives with it: every corner follows its
  two strongest bones, the bones are entities that animations move, and the mesh is bent
  once a frame (`Skin`). `PROP_Flag` in `examples/scene` waves on four bones; scene file
  format 3.
- **Every failure says what it is, on the TV.** A CPU fault (a read or write at an address
  that does not exist, an unknown instruction) is caught and reported like a panic: what
  kind, which address, where in the program. A stack that grows past its end is noticed
  at the next frame and reported instead of silently damaging the heap. A game whose
  level or character file is missing panics with the file's error. `examples/oops` fails
  in each way on purpose; all four were checked on a console.
- **More RAM on a PC and on the web, when asked.** `PS2_RAM_MB=64 ./x pc game --run`, or
  `?ram=64` in the page's address, raises the heap limit for trying things a PS2 could not
  hold. The default stays a PS2's 32 MB, and a run with another value says so.
- `Scenes::spawn_under` puts a scene (a character, a prop) on an entity of the game's own.
- **Saves on the web** are kept in the browser's storage and are there on the next visit.
- `examples/scene` is now a small walk-around game on this layout, with a character that
  has "Idle" and "Walk" animations (18 checks on console, PC and web). Its source is
  `art/Hamlet.blend`, with a glTF exporter set up on every collection.

### Added (accuracy)
- **Shaded triangles are bit for bit the console's, on PC and web.** The graphics chip
  does not weigh a triangle's three corner colours at each pixel: it starts from one
  corner, steps with gradients made from a reciprocal of the area that keeps only 8
  significant bits, and works in blocks of 8 by 2 pixels. That was worked out from 52
  framebuffer dumps of a real console (`examples/shades`: shapes, sizes, positions between
  pixels, colours, alpha) and built into `ps2-softgs`. All 52 pictures now come out byte
  for byte the same on a PC as on the console, and `examples/triangle` has the console's
  checksum (0x22115fbb) everywhere. Textured triangles and depth are not measured yet.

### Performance
- **Float arithmetic runs as FPU instructions, not calls.** The compiler turns every `f32`
  add, subtract, multiply and divide into a call to a small routine (it does not trust
  the PS2's FPU); the post-link step now replaces each call with the one instruction the
  routine consists of: about 2,800 places in Pebble Rally. Pictures are bit for bit the
  same (`quads`, `sprites`, `cubes` and `models` keep their checksums on a console).
- **A mesh's bounding ball is centred on the mesh**, not on its origin. Level pieces
  modelled away from their origin had balls up to eight times too large, were never
  culled and were always cut on the CPU.
- **A VU1 program that never waits.** The old program was 110 instructions but about 300
  cycles a triangle, because nearly every instruction waited for the result of the one
  before. The new one interleaves the three corners and the start of the next triangle:
  70 instructions, 70 cycles. It also tests every triangle against what can be drawn
  (the `clipw` instruction, with a matrix that makes its bits mean near, far and the
  1023 pixels around the screen's centre): triangles beyond the far distance are skipped
  and ones that cross it are drawn with their depth held, so a mesh no longer falls to
  the CPU for touching the far distance. On a console its output matches the Rust
  reference bit for bit (`vu1test`, 12 checks) and `cubes` and `models` keep their
  checksums.
- **Meshes at the edge of the view are shared.** A solid mesh that reaches the near
  distance or the sides goes to the vector unit like any other: it draws every triangle
  that is wholly inside and skips the rest, and the CPU cuts and draws only those. Both
  place corners on the screen with the same numbers in the same order. The ground under
  the camera in the walk-around: 0.3 ms on the CPU instead of 0.9 ms.
- **See-through meshes go to the vector unit** like solid ones, in far-to-near order with
  the ones cut on the CPU.
- VU1 batches are queued without allocating, unchanging mesh data is flushed from the
  cache once instead of every frame, meshes are set up from their matrices without taking
  transforms apart, and bones bend each position once instead of each triangle corner.
- **Transforms are passed down only where something moved.** On one CPU core, Bevy's own
  system walks every parent-child tree every frame; this engine's version skips trees and
  branches in which nothing changed, with the same results. Pebble Rally's level of 300
  objects that never move: 0.4 ms less a frame.
- `FrameStats::profile` says where a frame's time went, down to the parts before drawing
  (clock and controller; the game's systems; animation, transforms and bones).
- On a console: Pebble Rally 6.4 ms of work a frame (was 13.6 ms), the walk-around 3.3 ms
  (was 6.7 ms), `models` (900 triangles) 2.5 ms (was 3.2 ms).

### Changed
- **Pebble Rally** is built on the same layout from `art/Circuit.blend`: the road's centre
  line comes from `Waypoint` objects, posts and trees from `PropSpawn` objects, the cars
  from `CH_Car`. 13.1 ms of work a frame on a console.
- Pebble Rally: d-pad up and down accelerate and brake, so the arrows and W A S D drive in
  a browser.
- Assets may sit in folders and have long names. On a disc each file is stored under a
  short name worked out from its path.
- Starting an animation returns the objects it does not move to their rest pose (Blender
  leaves unchanging channels out of an export).
- `./x new` creates a game with `art/`, `assets/` and `src/`.

### Fixed
- **Blender colours came out too dark.** Material colours and vertex colours are amounts
  of light in glTF and Blender; the converter wrote them to bytes as they were, so
  Blender's middle grey arrived as 55 instead of 128. They are now encoded for the screen
  (sRGB), as textures always were. Scenes exported before this look brighter after a
  rebuild; the two example `.blend` files were adjusted to keep their look.
- `./x ps2`: when linking failed, the previous build's program could be run in its place.

## [0.9.0] - 2026-12-17

### Added
- **Blender scenes.** Export a scene as `.glb` into a game's `assets/` and it is on the
  console at the next build: `tools/gltf2scene.py` converts it to a compact `.scn` file plus
  palette textures, and `Scenes::load` / `Scenes::spawn` turn it into entities with names,
  parents, meshes, materials, the scene's camera and sun. Object animations play through
  `AnimationPlayer`. See [docs/BLENDER.md](docs/BLENDER.md) and `examples/scene`
  (14 checks, verified on a console).
- **VU1 for every kind of mesh.** A new vector-unit program (`vu/mesh.vsm`) transforms,
  lights and culls textured, smooth-shaded and vertex-coloured meshes, and each batch
  carries its own texture and test settings. Meshes are laid out for it once and sent by
  reference, so the CPU writes 16 quadwords per batch instead of copying triangles. On the
  console its output matches the Rust reference bit for bit. `models`: 900 triangles in
  3.2 ms of work (was 368 in 7.6 ms). Pebble Rally: 11.3 ms a frame (was 15.8 ms).
- **Saves.** `Saves::new("SLUS_990.02", "Pebble Rally")` as a resource, then `store(name,
  bytes)` and `load(name)`. On the console a save goes into the game's own folder on the
  memory card, with the two icon files the console's browser needs (the icon is a small
  gem, generated by the engine); on a PC into `saves/`. `examples/saves` (7 checks) passes
  on a console and a PC. Not checked yet: how the save looks in the console's browser.
- **Music.** `Audio::play_music("tune.wav", true)` plays a long recording straight from
  its file, a frame's worth at a time, mixed with the sound effects; its length costs no
  memory. Put an `.mp3`, `.ogg` or `.flac` in `assets/` and the build converts it.
  `examples/music` (6 checks) passes on a console (3.9 ms of work a frame) and a PC; the
  console's sound output was recorded to confirm it. `ps2_rt::fs::File` reads a file piece
  by piece on every platform.
- **`./x new <name>`** starts a game in `games/<name>/` from a starter that loads
  `assets/level.glb` and lets you walk around in it with a following camera.
- **Materials** on `Mesh3d`: `AlphaMode::Cutout` (alpha test) and `AlphaMode::Blend`
  (see-through, drawn last from far to near), `repeat`, `double_sided`, `unlit`, `opacity`.
  Meshes can carry exported normals (`Mesh::with_normals`) and vertex colours
  (`Mesh::with_corner_colors`).
- **8-bit palette textures.** A picture with at most 256 colours is stored with one byte a
  pixel and a 1 KB palette: a quarter of the video memory. Loading picks the format by
  itself. Textures may be up to 512x512, and `Screen::free_textures` gives the memory back.
- **Parents.** `TransformPlugin` is part of `Ps2Plugin` and the 3D renderer draws from
  `GlobalTransform`, so child entities follow their parents as in any Bevy app.
- `tools/assets.py`: runs before every build and prepares `assets/` (scenes, pictures) into
  `target/assets/<game>/`; `.png` and `.jpg` files can now be dropped in directly.
- The software GS places texture blocks in video memory exactly as the console does, and
  models repeat wrapping, the alpha test and blended triangles.

### Changed
- `FrameStats::triangles` counts triangles handed to the graphics hardware: for meshes on
  the vector unit that is all of them, since back faces are dropped there.
- Meshes at the edge of the view: each triangle is first sorted into "all in", "all out"
  or "crosses an edge", and only the last kind is cut.
- A game's files are read only from where the game was started (`host:`, the disc or USB)
  instead of trying each device in turn, which could stall a console.
- Files are read in one piece at their exact size, not in 4 KB steps into a growing buffer.
- Sound is handed to the driver according to how much it still holds, so a slow frame or
  the small difference between TV and sound clocks no longer produces clicks.
- The Wavefront OBJ loader takes negative indices and loads large models in linear time.

### Fixed
- The left and right sticks did nothing on a console until the player pressed ANALOG: the
  controller is now switched to analog mode, and locked there, when it is plugged in.
- A graphics transfer of more than 65,535 quadwords (a 512x512 32-bit texture, or a very
  large VU1 queue) was cut short on the console only.
- `Screen::free_textures` no longer gives away the built-in font's memory.
- A WAV file with an absurd chunk length could loop or panic on 32-bit platforms.
- Pebble Rally's on-screen text was off-screen on NTSC consoles.

## [0.8.0] - 2026-12-17

### Added
- **Pebble Rally** (`examples/rally`): a small 3D racing game built only with this project.
  Three laps of a circuit against three computer drivers, with arcade car physics (engine,
  brakes, tyre grip and sliding, grass, bumping), a chase camera, an on-screen display and
  sound. Runs at full frame rate on the console (about 14 ms of work per 20 ms frame) and
  on PC and web from the same code.
- `ps2_rt::float::{sin, cos, atan2}`: fast `f32` trigonometry (the usual maths library
  computes these in double precision, which the PS2 has no hardware for).
- `FrameStats::draw_3d_micros` and `draw_2d_micros`.
- **VU1.** 3D meshes that are completely in view are transformed and projected by the PS2's
  second vector unit and sent from there straight to the graphics chip
  (`ps2_gs::vu1`, program in `crates/ps2-gs/vu/transform.vsm`, built by `tools/build-vu.sh`).
  On the console the `cubes` frame went from 2.9 ms to 1.7 ms of work with the identical
  picture. On PC and web a Rust reference of the same steps runs; on the console the
  program's output was compared with that reference bit for bit (`examples/vu1test`).
- **Assets and disc images.** `ps2_rt::fs::asset(name)` finds a game's file wherever the
  game runs (`host:`, the disc, USB). `Meshes::load_obj` / `Mesh::from_obj` read Wavefront
  OBJ models; `Display::load_image_asset` and `Audio::load_wav` load pictures and sounds by
  name. `./x ps2 <example> --release --iso` (`tools/make-iso.sh`) builds a bootable disc
  image with the program, the sound driver and the asset files. Example `assets` (8 checks).
- **Sound.** New crate `ps2-audio`: `Sound` (tones and noise made in code, or 8/16-bit WAV
  files of any rate), a `Mixer` with 8 voices, volume, pitch and looping, and an `Output` for
  each platform: the console's sound chip through PS2SDK's `audsrv` driver, Web Audio in the
  browser, a WAV file on a PC (`PS2_AUDIO_DUMP`). In Bevy: the `Audio` resource. Example
  `beep`; on the console its 1000 Hz test tone was recorded from the audio output and
  measured at 999 Hz. `./x` puts `audsrv.irx` next to PS2 programs.
- **Smooth and textured 3D.** `Mesh3d::new(mesh, color).smooth().textured(texture)`:
  per-corner lighting blended across faces, and textures wrapped over meshes with
  perspective correction. `Mesh::sphere`, `Mesh::with_uvs`, `Mesh::with_face_colors`,
  `Mesh::merged` (several coloured parts as one mesh). `Screen::triangle_3d_shaded` and
  `Corner` in `ps2-gs`; ST/Q texture coordinates and textured Gouraud triangles in
  `ps2-softgs`. Example `models` (7 checks). On the console 368 such triangles take 7.6 ms.
  The console's picture differs from the software GS's in 2% of pixels, all but 8 of them by
  at most 2 per colour channel.
- `ps2-softgs`: packed GIF tags with several registers per loop, and PRIM set by the tag.
- `Mesh::new` (meshes keep face directions and a bounding radius), `Display::uses_vu1`.
- Examples `threads` (lists the console's threads and priorities) and `spin` (hangs on purpose).

### Changed
- A frame's VU1 batches travel in one transfer (`Vu1::draw` queues, `Vu1::flush` sends),
  instead of one transfer and one wait per mesh.
- 3D meshes are tested against the view before any per-mesh maths, the eye and light are
  brought into mesh space without a matrix inverse, and triangles are only cut against the
  planes their mesh can reach.
- The guard band is 3 screen half-sizes instead of 5 (see Fixed).
- `Mesh3d` gained `texture` and `smooth`; build it with `Mesh3d::new(mesh, color)`.
- 3D lighting and back-face removal are worked out in the mesh's own space (no per-corner
  world transform), which also speeds up the CPU path.
- Waits for the graphics hardware are bounded: if the chip stops accepting data the program
  panics with a message instead of hanging.

### Fixed
- A triangle spanning more than 2047 pixels is not drawn by the real GS (a ground tile under
  the camera left a hole). Triangles are now cut to a smaller guard band, and `ps2-softgs`
  refuses oversized triangles so the problem shows up off-console.
- VU1 batches run back to back overwrote output the GS was still reading; each batch now
  waits for the GS to finish reading the previous one.
- Resetting VU1 through the kernel switched the vertical-blank interrupt off, after which
  waiting for the next frame never returned; interrupt sources are restored after the reset.
- Programs now run at thread priority 64 instead of 1. ps2link's own thread has priority 20,
  so a program that looped without sleeping starved it and the console could only be reset
  by hand. A stuck program can now always be reset over the network (`examples/spin` proves it).

## [0.7.0] - 2026-12-17

### Added
- **3D.** `bevy_ps2`: `Camera3d`, `Mesh3d`, `Mesh` (`cube`, `cuboid`), `Meshes`, `Light`;
  flat shading, back-face removal, clipping against the near and far planes and a guard
  band, perspective projection for a 4:3 picture, 3D triangle count in `FrameStats`.
- **Depth buffer.** `ps2-gs`: `Screen::enable_depth` (16-bit, at the top of video memory),
  `begin_3d` / `begin_2d`, `triangle_3d` with sub-pixel positions; `clear` resets depth.
- `ps2-softgs`: 16-bit depth buffer with depth test and depth writes, flat triangles.
- Example `cubes` (9 checks; picture identical on PS2, PC and web, crc32 0x97fc3c44).
- `ps2-image`: `Image` and a QOI decoder/encoder written from the public specification;
  pads images to power-of-two textures.
- `bevy_ps2`: `Display::load_image`, `Display::load_image_file`, `Display::texture_size`,
  `ImageError`; sprites show the picture itself when the texture is larger.
- Asset files: `examples/<name>/assets/` is delivered by `./x` on every platform. On the web
  the page preloads them (outside the game's heap) and `fs::read("host:...")` returns them.
- `tools/img2qoi.py` and `tools/qoi.py` for converting and writing QOI images.
- Example `pictures` (11 checks, identical checksum on PS2, PC and web), with original art
  drawn by `make-assets.py`.

### Changed
- Sprites sample the texture at each pixel's centre. Before, a sprite whose size was not a
  power of two came out shifted by one texel on the console (and now, identically, in the
  software GS). Reference checksum of `sprites` changed accordingly.
- `ps2-softgs` computes sprite texture coordinates with a rounded-down reciprocal of the
  sprite size, which matches console dumps for power-of-two and other sizes alike.

## [0.6.0] - 2026-12-17

### Added
- **Textures.** `Screen::upload` copies a 32-bit image into video memory; `Screen::sprite`
  draws all or part of it at any size, tinted, blended by its alpha. A simple allocator
  places textures after the screen buffers and panics when the 4 MB are used up.
- **Text.** `ps2_gs::Font`: a built-in 5x7 font (space to underscore; this project's own design).
- `bevy_ps2`: `Sprite` and `Text` components, `Display::load_texture`,
  `Display::free_texture_kb`, sprite and text counts in `FrameStats`.
- `ps2-softgs`: image uploads, textured sprites, source-over alpha blending. Verified pixel
  for pixel against a console framebuffer dump, including the console's truncated
  texture-coordinate stepping on enlarged sprites.
- Example `sprites` (12 checks, reference checksum identical on PS2, PC and web).

### Changed
- `Packet` can hold several blocks (register writes and image data) and has no size limit
  per packet; `Packet::quadwords` now returns the size.

### Fixed
- Packets are marked end-of-packet. Without the mark the console drew correctly but the
  next framebuffer readback hung. `ps2-softgs` now refuses unmarked packets, so the mistake
  is caught off-console.

## [0.5.0] - 2026-12-17

### Added
- **Three platforms, six modes.** `./x <ps2|pc|web> <example> [--release] [--test|--run]`
  builds, runs and tests the same game for the console, a PC and the browser, in debug and
  release. See `docs/PLATFORMS.md`.
- `ps2-softgs`: a software model of the graphics chip with 4 MB of video memory. Sprites are
  exact against console framebuffer dumps; triangle coverage is exact, Gouraud colours within
  1 per channel. Unmodelled features panic.
- The same limits on every platform: heap capped at 26 MiB (`ps2_rt::heap::LIMIT`) by the
  allocator, a console-sized stack, and a build-time check that a PS2 program fits its
  4 MiB (`tools/elf-size.py`).
- `ps2_rt::heap::peak`, `ps2_rt::platform`, a frame-based game clock on PC and web.
- Web build: `web/index.html` and `web/ps2.js` (canvas, keyboard and gamepad input, 50/60 Hz
  pacing), and `tools/web-test.mjs` to run web builds as tests under Node.
- PC build: `tools/pc-test`; `PS2_FAST`, `PS2_DUMP`, `PS2_REGION` environment switches.
- Every example has a PC entry point (`src/main.rs`); the game itself stays in `src/lib.rs`.
- Debug profile shared by all platforms (checks on, light optimisation).

### Changed
- `./build` is replaced by `./x`. PS2 programs are now in `target/ps2/<debug|release>/`.
- Plain `cargo build`/`cargo test` target the host; PS2 flags moved from `.cargo/config.toml` into `./x`.
- `ps2_rt::heap::used` counts Rust allocations (it used to report the C heap's total).
- `examples/triangle` writes its raw picture to `host:triangle.raw` for cross-platform comparison.

### Fixed
- `ps2-softgs` was written against console measurements: the bottom edge of a triangle is not drawn.

## [0.4.0] - 2026-12-17

### Added
- `bevy_ps2` crate with `Ps2Plugin`:
  - a runner that updates the app once per vertical blank;
  - a time source for `bevy_time`, from the CPU cycle counter;
  - the controller in port 1 as a Bevy `Gamepad` (buttons and both sticks);
  - 2D rendering of `Quad` + `Transform` entities, sorted by `z`, with `ClearColor`;
  - `FrameStats`: work time, frame period and quad count of the last frame.
- `ps2-gs`: double buffering (`Screen::flip`); readback reads the buffer on screen.
- Example `quads`: a Bevy game loop with 500 bouncing quads and a controller-steered square
  (8 checks, including a reference checksum).
- Screenshots in `docs/images`.

## [0.3.0] - 2026-12-17

### Added
- Bevy's `App` and ECS (`bevy_app`, `bevy_ecs` 0.20) build for and run on the console.
- Example `ecs-bench`: measures Bevy's frame time and memory with 0, 1000 and 5000 entities.
- `ps2_rt::time`: CPU cycle counter, `measure`, `micros`.
- `ps2_rt::heap::used`: bytes currently allocated.
- `ps2-rt`: `__atomic_load_N` / `__atomic_store_N` routines for 8, 16 and 32 bits.

### Changed
- Target: `core::sync::atomic` now offers load/store atomics up to 32 bits (`max-atomic-width: 32`,
  `atomic-cas: false`). Some Bevy dependencies need those types to exist. Compare-and-swap
  still comes from `portable-atomic`.
- Builds pass `--cfg crossbeam_no_atomic`, which crossbeam needs on targets without native atomics.
- README rewritten: status, measurements, how it works. Roadmap restructured by version.

### Fixed
- `./build` failed to link examples with a hyphen in their name.

## [0.2.0] - 2026-12-17

### Added
- `ps2-pad`: controller support (buttons, analog sticks) through the console's pad drivers.
- `ps2_rt::fs`: read and write whole files on `host:`, `mc0:`, `mass:`, `rom0:` and other devices.
- `ps2_rt::test::Checks::report`: report a test result and keep the program running.
- `ps2-sys`: declarations for file access, IOP module loading and libpad.
- Examples: `files` (6 checks) and `gamepad` (4 checks, then an interactive demo).

### Changed
- `Screen::wait_vsync` sleeps on a semaphore signalled by the vertical-blank interrupt instead of
  polling a register.
- Licence is now MIT only (was MIT OR Apache-2.0).

### Fixed
- A program that drew every frame without sleeping starved ps2link, so the console could no
  longer be reset over the network.

## [0.1.0] - 2026-12-17

First version. Everything below was verified on a real PS2 (SCPH-70004, PAL).

### Added
- Rust target description for the PS2's CPU (`ps2-ee.json`) and a pinned nightly toolchain.
- `./build`: compile with cargo, link with the PS2 GCC against PS2SDK, fix up and check instructions.
- `tools/r5900-fixup.py`: rewrites unsupported float compares; rejects instructions the CPU lacks.
- `tools/ps2-test`: runs a program on the console and returns its pass/fail status.
- `ps2-sys`: declarations of the PS2SDK C functions in use.
- `ps2-rt`: `entry!`, `print!`/`println!`, global allocator, panic handler, hardware `f32`
  arithmetic, critical section for `portable-atomic`, test protocol.
- `ps2-gs`: video mode setup (PAL/NTSC), GIF packets over DMA, rectangles, shaded triangles,
  vertical sync wait, framebuffer readback with CRC-32.
- Examples: `hello`, `selftest` (25 checks), `triangle` (5 pixel checks).

[Unreleased]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.12.0...HEAD
[0.12.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ekinbasarkomur/bevy-ps2/releases/tag/v0.1.0
