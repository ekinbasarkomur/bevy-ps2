# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
uses [Semantic Versioning](https://semver.org/). Before 1.0, minor versions may break APIs.

## [Unreleased]

Large worlds: tiles streamed around the player, objects and props by distance, versions
by distance. Built and checked on a PC and the web, and linked for the console. The draw
distance, the occluders, the blasts and the city have run on a console and are timed
there; **the rest has not**, unless its entry says so. Tiles have run there **only with the
files coming through the network**, not from a disc or a USB stick.

### Breaking
- **The rules of a game are no longer in the engine.** Health, death, teams,
  resistance, the names of kinds of damage, the scale of a part, the push of a hit and
  what a death sets off came to `develop` after 0.12.0 as parts of `bevy_ps2`. They are
  rules, and not every game's, so they left before they were ever released. A game
  built on 0.12.0 has nothing to change. One built on `develop` since then gets them
  from the library beside the engine, `crates/rules`, under the same names, with the
  same fields, in the same frames:

  1. In `Cargo.toml`: `rules = { path = "<the engine>/crates/rules" }`.
  2. `use rules::{Health, Died, ..}` in place of `use bevy_ps2::{Health, Died, ..}`.
  3. Add the plugin of each rule you use. A component whose plugin is missing does
     nothing.
  4. If a Blender file sets the properties: one call for each rule in place of
     `app.property::<..>(..)`.

  | Was in `bevy_ps2` | Now | Plugin | From Blender |
  |---|---|---|---|
  | `Health`, `Hurt`, `Died` | `rules::` the same | `HealthPlugin` | `rules::health::properties(&mut app)` |
  | `Hurtbox::of(owner).scaled(2.0)` | `Hurtbox::of(owner)` (the engine's) with `rules::HurtScale(2.0)` beside it | `HurtScalePlugin` | `rules::part::properties` |
  | `Team` | `rules::Team` | none | `rules::team::properties` |
  | `Resistance` | `rules::Resistance` | `ResistancePlugin` | `rules::resist::properties` |
  | `Damage::PHYSICAL`, `FIRE`, `OWN` | `rules::kind::PHYSICAL`, `FIRE`, `OWN` | | |
  | `KnockOnHit` | `rules::KnockOnHit` | `KnockPlugin` | `rules::knock::properties` |
  | `SoundOnDeath`, `BurstOnDeath`, `DespawnOnDeath` | `rules::` the same | `SoundOnDeathPlugin`, `BurstOnDeathPlugin`, `DespawnOnDeathPlugin` | `rules::death::properties`, or `sound_`, `burst_` and `despawn_properties` |
  | `BlastOnDeath` | `rules::BlastOnDeath` | `BlastOnDeathPlugin` | `rules::blast::properties` |

  One thing behaves differently: a blast that reaches several parts of one body counts
  by the nearest part, and `HurtScale` then scales that hit. Before, it counted by the
  part that took most after scaling. The checks of `hitboxes`, `projectiles`,
  `reactions`, `blast` and `moves` pass as they were written, with the same numbers.

### Added
- **A game set up in Blender alone.** `examples/playground`: a machine that cuts a guard, a
  character with its camera and its drone, thorns, a door that chimes, a drop that heals,
  each by the custom properties of its object, with 23 checks of what the properties do.
  The page [A playground set up in Blender alone](docs/blender/playground.md) shows where to
  click and what to type. **Not run on a console yet.**
- **`Collider` from Blender**: `Collider` = a radius makes an object a solid ball that
  blades, shots and blasts meet, `ColliderHalf` beside it a box, with `Layers` and `Mask`
  as for a `Trigger`. Before, only a trigger could come from Blender, and hits pass
  through triggers. Opt-in: `app.property::<Collider>("Collider")`.
  ([The section](docs/collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties).)
  **Not run on a console yet.**
- **Saves that outlive a write cut short.** `Saves::new(..).in_two_copies()` keeps every
  save in two files; a write goes to the one that is not the newest whole copy, and
  loading takes the newest whole one (a number and a checksum in each). Switching the
  console off during a write then costs that write, not the save before it. Opt-in, for
  every way of saving; saves of released games load as before. A unit test cuts the write
  at every step and byte, and `examples/slots` has three checks for it (24).
  ([When the power goes off](docs/saves.md#when-the-power-goes-off).) **Not run on a
  console yet.**
- **Settings written in the background**: `SettingsPlugin::new("settings").in_background()`,
  in `examples/gleamway`. Opt-in. **Not run on a console yet.**
- Both of these are linked only by a game that asks for them: beside about 0.6 KB for the
  places they hook into, a console program with saves and neither of them does not grow.
- **Timing runs for the console.** `draw-distance`, `city`, `occluders` and `blast` have
  a feature `measure` (`./x ps2 city --release --features=measure --test`) that prints a
  line of microseconds for each setting, the mean of 25 to 100 frames. A normal build has
  none of it. What they gave on a console is in the guides, and the table "Starting
  values" of [The three distances](docs/distances.md#starting-values) rests on it.
- **Saves written in the background.** A memory card takes 0.7 to 0.9 seconds for the
  smallest save, and `Saves::store` stops the game for it.
  `Autosave::default().in_background()` writes the autosave while the game goes on, and
  `Saves::store_in_background` (with `BackgroundSavesPlugin`, and a `SaveWritten` message
  for the result) does it for a game's own saves. The same files are written in the same
  order with the same errors: `store` runs the same code and waits for it. Several saves
  wait for each other, `load` gives what is on its way, `store` and `delete` wait for
  the rest, and the end of the program waits for the file being written. Opt-in: an
  `Autosave` stops the game as before unless told otherwise. On a console `examples/saves`
  writes 20,000 bytes in 79 frames, with 2.9 ms of work in the longest of them. `slots`,
  `launches` and `gleamway` have not run on a console since. On a PC
  and the web a file is still written at once. ([Writing while the game goes
  on](docs/saves.md#writing-while-the-game-goes-on).)
- `ps2_rt::card`: the memory card's own service, for work that goes on while the game
  runs. `Snapshot::row` reads one row of the picture back instead of all of it.
- **A library of game rules beside the engine: `crates/rules`.** What a hit means,
  written with nothing but what a game's own code can use: `Health` with a time without
  harm, `Hurt` and `Died`; `HurtScale`; `Resistance` and names for two kinds of damage;
  `Team`; `KnockOnHit`; `SoundOnDeath`, `BurstOnDeath`, `DespawnOnDeath`,
  `BlastOnDeath`; and, new, `HealOnTouch` (a pick-up that heals) and `ComeBack` with
  `TellRevived` and the message `Revived` (the dead stand up again, at a place the game
  names; `Health::revive`, `Health::reset`). One short file and one plugin a rule, to
  depend on or to copy: a game has the code of the rules it adds. The sets `RuleSet`
  say when they run, so that a rule of your own goes between them. Their Blender
  properties are registered by the game and written into its `assets/properties.json`,
  where the add-on finds them under "Rules". Guides:
  [Rules are yours](docs/rules.md), step by step with every snippet compiled, and
  [the library's reference](docs/rules-reference.md). What belongs in the engine and
  what does not is now written in `CONTRIBUTING.md` and `docs/ARCHITECTURE.md`. **Not
  run on a console yet.**
- **What the engine gained so that rules can live outside it.** `HitGate { key, sends }`:
  a number on each side and a function of the game's, asked before a hit is sent, so
  that a projectile flies through a friend without using up a pierce. `HitSides`: the
  engine's own questions about the two sides of a hit, for a system that sends hits
  itself. `Blasts::set_off`: a blast from any system. `Cue::named`: a sound by its
  file's name. `expect_hits` and `expect_blasts`: the engine's messages made known
  before anything sends one. `Blast::from_properties`. A game that uses none has none
  of their code.
- **`examples/thicket`: a small game whose every rule is the game's own.** A gardener
  with five health clears a walled garden with a hoe and thrown ember jars: a beetle
  whose shell takes a quarter of a blow, mosslings that take fire twice (a hedge
  shelters one), pods that burst when they die and go up a frame apart, a dewdrop that
  heals, a scarecrow on the gardener's side set up in Blender alone, dying, and coming
  back at the gate. One kind a file; plays itself by a script; 29 checks on a PC and
  the web. **Not run on a console yet.**
- **Blasts: damage over an area that falls off with distance.** `Blast { radius, damage,
  falloff, inner, edge, filter, owner, hurts_owner, spare, walls, every, life, despawn
  }` on an entity with a `Transform` hits every collider its filter sees within
  `radius`, once, by `damage × share` for the distance to the nearest point of the
  collider's shape: whole within `inner`, then down to `edge` at the radius in a
  straight line (`Falloff::Linear`), an S (`Smooth`) or not at all (`None`); the push
  (`Damage::knock`) falls off the same way and points away from the middle, so the rules
  library's `KnockOnHit` on a target throws it outwards. It is applied once and its
  entity despawned, or again and again (`Blast::burning(every, life)`: a patch of fire).
  The owner is spared unless told otherwise, and always whom its `HitGate` refuses; a
  body of `Hurtbox` parts counts once, by the nearest part; with `.blocked_by_walls()`
  (`BlastWalls::LEVEL`) a target is sheltered when the level is in the line from the
  middle to it. Each target gets the usual `HitLanded`, so health and every reaction
  work unchanged, and a `BlastHit` beside it with the middle, the distance and the
  share; each application sends a `Blasted` (the place for the flash and the sound). A
  component sets a blast off for you: **`BlastOnHit`** beside a `Hitbox`, a `Projectile`
  or a `Shoot`, at the point of each hit and where a projectile ends, in the frame of
  the contact (a burning blade is the plain blade plus this one component; a rocket is a
  projectile plus it). A system of the game's does it with the parameter **`Blasts`**
  (`set_off(&blast, centre, source, level)`): the rules library's `BlastOnDeath` is five
  lines on it. From Blender: the properties `Blast` and `BlastOnHit` (the radius) with
  `BlastDamage`, `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`,
  `BlastMask`, `BlastWalls`, `BlastSpareHit`, `BlastEvery` and `BlastLife` beside them.
  With the `debug` feature, `draw_blasts` and `DebugDraw::blast` show them. The jobs are
  enlisted by the first component of each kind: a game without one has none of the code
  (`hello`, `quads` and `rally` are byte for byte as they were, on the console and the
  web). The first blast adds 68 KiB to a console program that already has hit areas and
  health, 87 KiB to one with neither (measured in `hitboxes` and `quads`); about half of
  it is Bevy's code for making three messages known. `BlastOnHit` alone adds 70 KiB;
  walls add 0.5 to 5. ([Blasts](docs/blast.md).)
- **`examples/blast`: a yard of dummies.** A bomb on a fuse among dummies 1 to 7 metres
  away (they take 60, 48, 36, 24, 12 and nothing; one behind a wall is sheltered; one is
  pushed 15 cm straight away; the owner is not hurt), a patch that burns five times
  where it went off, a burning blade beside a plain one (10 and 12 of fire on the one it
  touches, 7.4 on the one beside, half on one with a `Resistance` from the rules
  library), a rocket that bursts on a dummy and one at a wall, and three barrels made by
  Blender properties that go up a frame apart. Twenty-six checks, on a PC and the web.
  **Not run on a console yet.**
- **Occluders: what stands behind a large solid thing is not drawn.** `Occluder` on an
  entity is a box, in the entity's own space, that nothing can be seen through from any
  side: the box of the entity's mesh (`Occluder::from_mesh()`, with `.margin(metres)`
  for parts that stick out and `.only()` for a box that is never drawn itself) or one
  given by its half sizes (`Occluder::new`). With the resource `Occlusion { max_occluders,
  min_screen_size, every, from }` in the game, each frame the few occluders that cover
  most of the picture are taken (eight unless told otherwise, sixteen at most), and
  every mesh in view whose ball is wholly behind one of them is left out before any of
  its corners are worked on: inside a plane through the camera and each edge of the
  box's outline, and wholly past one of the box's far sides. It stays spawned and goes
  on moving, animating and colliding, and carries the marker `Occluded` for the game to
  read; `OcclusionStats` counts what was used, tested and left out. Covered: every
  `Mesh3d` (a skinned one by the ball of its pose) and each copy of an `Instances`; not
  billboards, shadows or particles. An occluder that is not drawn itself (the game's
  `Hidden`, out of the draw distance), or that the camera is inside or nearer to than
  its near plane, hides nothing. One occluder at a time: two never work together. No
  hysteresis: a thing is drawn the frame any of its ball shows. From Blender: the
  custom property `Occluder`, with `OccluderMargin` and `OccluderOnly`
  (`app.property::<Occluder>("Occluder")`). `OccluderBox` and `HiddenVolume` are the
  box in the world and what it hides from a place, for a game's own questions.
  `Mesh::corner_box()` gives a mesh's box. With the `debug` feature,
  `draw_occluders` draws each box and a line from everything left out to what hides
  it. Two jobs, enlisted by the first `Occlusion` or `Occluder`: a game with neither
  has none of this code (`hello`, `quads` and `rally` are the same size to the byte,
  for the web and for the console). The draw distance's job now runs one place before
  the last, so that the occluders' job reads what it left out. (`docs/occluders.md`.)
  **Not run on a console yet.**
- **`examples/occluders`.** A street between two rows of six tall blocks, each an
  occluder by a property in the level, with 588 crates, 90 copies of a bollard, two
  sliding crates and a swaying reed in the yards behind them: 22 checks. On a walk of
  185 m everything left out is looked at from the camera (more than 100,000 things) and
  none could be seen. At eleven places the same view is drawn with occlusion on and
  off and the two pictures have the same checksum, among them: past a roof that sticks
  out, through an arch, 60 cm from a wall that the camera's near distance cuts away,
  with a block the game has hidden, with a draw distance, from a roof and from 400 m
  above. Over the six street-level places 2,920 triangles are drawn instead of 15,508
  (82 % fewer). Linked for the console: 2,327 KiB of RAM. **Not run on a console yet.**
- **A game can order its systems against the engine's: `Ps2Systems`.** The engine's
  own systems had no public names, so a game could not write `.before(..)` or
  `.after(..)` against them, and a system in `PostUpdate`, `PreUpdate`, `First` or
  `Last` ran on whichever side of the engine's work Bevy happened to choose. Six names
  now stand for them: `Ps2Systems::ReadInput` (the controllers are read, in `First`),
  `EarlyJobs` (`PreUpdate`), `Jobs` (`PostUpdate`, before transforms are passed down),
  `LateJobs` (`PostUpdate`, after), `Draw` and `Present` (`Last`).

  ```rust
  app.add_systems(
      PostUpdate,
      (
          // A camera of the game's own: after movement, in the same frame.
          my_camera.after(Ps2Systems::Jobs).before(TransformSystems::Propagate),
          // `OverlapStarted` read in the frame the overlap began.
          hits.after(Ps2Systems::LateJobs),
      ),
  );
  ```

  So the engine's messages no longer have to be read a frame late: a reader in
  `PostUpdate` after `Ps2Systems::LateJobs` gets `OverlapStarted` and `OverlapEnded` in
  the frame they are written, and one after `Ps2Systems::Jobs` gets `Landed`, `Jumped`
  and animation events (a reader in `Update` gets them the next frame, as before).
  The names are for ordering only: they cannot be joined or given a condition. The
  order and the cost of the engine's systems are unchanged, and a game that names none
  has no code for them: `hello`, `quads` and `rally` are byte for byte the size they
  were, on the web and for the console. `examples/lifecycle` proves each name with a
  check (35 checks, from 29), a unit test runs one system on each side of every name,
  and `docs/lifecycle/engine.md` and the reference say where to use them. **Not run on
  a console yet.**
- **Moves that are not a walk, for a character moved by `MoveIntent`.** Until now a
  character the engine walks could only go where it wished at its walking or running
  speed; for a dash or a knock-back the game had to take the `MoveIntent` away and call
  `Character::walk` itself. Three components beside the intent give it a velocity, and
  the engine walks it by that on the same collision. `MoveOverride` replaces the wish
  for a while: `timed(velocity, seconds)` (a dash, a roll, a lunge),
  `slowing(velocity, rate)` (a speed that runs out), `down(speed)` (straight down
  until it lands, whatever gravity says), `hold(seconds)` (held still, for an attack's
  recovery), `new(velocity)` (until removed), with `for_seconds`, `vertical`,
  `until_landed` and `keep_facing`; the engine removes it when it is over, so
  `Without<MoveOverride>` is "the move is over". `MovePush(velocity)` is added to
  whatever moves the character and changes neither state nor facing: with
  `KnockOnHit::carried()` (the rules library's) and three lines it is a hit's
  knock-back that walls stop.
  `Momentum { acceleration, deceleration, air }` makes the wish gain and lose speed at a
  rate (also from the Blender property `Momentum`). During an override the intent's
  crouch is obeyed and its jump is taken and not made. New state
  `CharacterState::Driven`: on the ground and moved by a `MoveOverride`, for exactly as
  long as the component is there, so a table of animations keyed on the state is never
  told `Idle` at 12 metres a second. A game that names none of the three keeps the job
  it had (`examples/motor` is 3,001 bytes smaller on the web and 5,544 on the console
  than before; `hello`, `quads` and `rally` are the same byte for byte). The first of
  them swaps the job for a wider one (`jobs::enlist_instead`), about 37 KB on the web
  and 48 KB on the console. `examples/moves` (25 checks on a PC and in a browser): a
  player that dashes, slides under a beam and plunges, a lunger held for its recovery,
  a pair with and without `Momentum`, a character and a crate hit by the same trap.
  Guide: docs/collision.md, "Moves that are not a walk". **Not run on a console yet.**
- **A clip whose time the game sets: `StateClip::driven()`.** An entry of an
  `AnimateByState` table marked `driven()` is switched and cross-faded to like any
  other but never played: every frame it shows the pose at `by_state.time`, seconds
  the game writes in `Update` (a vault that must be half-way when the body is, a lever,
  a charge). Read after `Update` and before the frame's pose is mixed, on the body, in
  a cross-fade and on a layer. The same for sprites: `StateFrames::driven()` with
  `SpriteAnimByState::time`, and `SpriteAnimation::seek(seconds)` to show the frame due
  at a time. `examples/states` has five checks more (20): a driven figure compared bone
  for bone, on every frame, with one whose player is set by hand, with a time that runs
  up and back down; and a driven sprite. **Not run on a console yet.**
- **`examples/city` and a guide to the three distances.** A small city made in
  Blender by a script (`make-city.py`, which builds `art/City.blend` through the
  add-on's functions and exports it): eight tiles of 128 m streamed by `Tiles`, 97
  buildings, 63 bins, 16 cars, 32 lamps and 8 spawners of pedestrians. Each kind is
  one Rust file with its own distances: `Building` (there from 220 m, always drawn,
  in three levels of detail made by hand, by the converter, and as files of their own
  with each copy's distances), `Car` (there from 120 m, drawn within 40 m, driving on
  while not drawn), `Bin` (40 m and 30 m from its prop; one copy 90 m and 70 m from
  its marker), `Lamp` (its glow's distance set in code), `Pedestrian` (from a
  `Spawner`; bones at rest while not drawn), `Ground` (each tile's, in pieces of 64,
  32 and 16 m) and `Player`. The d-pad steps the draw distance (40, 60, 80, 120 m,
  off), the ground's pieces and the fog, which is paired with the distance (from half
  of it to nine tenths); the screen counts entities, meshes drawn, too far and out of
  view, triangles, versions showing, tiles, objects, and cars driving unseen. A tour
  of 310 m with 25 checks on a PC and in a browser: a bin does not exist beyond its
  spawn radius, exists undrawn, is drawn, is gone again; one copy's own values win;
  the three ways to set a draw distance agree (14,615 looks, none wrong); every
  building shows the version its distance asks for; a car that was too far to draw
  drove on and came back in its place; with the distance at 80 m, 1,236 of 2,786
  triangles are drawn at a street corner (44 %), and 1,737, 1,236 and 932 with
  pieces of 64, 32 and 16 m; the example's own count of meshes outside the camera's
  view is the engine's in every frame; tiles load and unload; memory stays within its
  budgets. It also reports, without checking: a billboard off the sides of the screen
  is not sent to the graphics hardware and not counted as drawn, but is placed and
  sorted first; a 2D sprite off the screen is counted in `FrameStats::sprites`; and
  for later work on occluders, 2 to 12 % of the triangles drawn at street level are
  wholly behind buildings with the draw distance on, 15 % with it off (an estimate).
  `docs/distances.md` ("The three distances") is the guide, with the city as its
  worked example: pictures of the add-on's panel for each thing and of the rings in
  the 3D view, the city from above, each level of detail, the ground's pieces, fog on
  and off, a table of starting values (marked as estimates until a console measures)
  and a table "Try changing" whose rows were each tried. `docs/city.md` is the tour of
  the example. Pictures are made again by `tools/doc-shots/run.sh` (Blender),
  `tools/doc-shots/city-frames.sh` (the game, by a photo tour behind the example's
  feature `shots`) and `tools/doc-shots/city_rings.py`. No engine code changed.
  Linked for the console at 3,003 KiB of RAM of 4,096. **Not run on a console yet**
  (`console-todo/city.md`).
- **Ropes, chains and cables by component.** `Rope { length, segments, iterations,
  stiffness, gravity, damping, start, end, lay, collide, radius, friction }` on an
  entity is a line of up to 32 points moved once a frame by Verlet's method, its
  segments pulled to their length several times a frame. Either end is free or held
  (`RopePin::Here`: the rope's own entity; `Point`: a point of the world;
  `Entity(entity, offset)`: another entity, where it is this frame), so the same
  component is a hanging rope, a cable between two posts, or a rope tied to something
  that moves; `Rope::hanging`, `Rope::between` and `Rope::loose` make the three. With
  `collide: RopeCollide::LEVEL` (or `.colliding()`), its points are stopped by the level (`Collision::sweep_ball`; the level
  found as `collision_for` finds it, or named by `WalkOn`) and lie on it with friction.
  The engine keeps the points in a `RopePoints` beside the rope: read them (`points`,
  `end`, `segment`, `length`, `stretch`, `nearest`, `touching`), push them (`push`,
  `push_all`, `set_point`), lay the rope out afresh (`reset`). With an `Instances` on
  the same entity the engine lays one copy of its mesh along each segment, so a rope is
  drawn with no code. A rope that has not moved 12 mm for a second and a half sleeps
  (`resting`) and then costs nothing, not a single question to the level, until a pin
  moves, a field changes or it is pushed. From Blender: the property `Rope` (the
  length) with `RopeSegments`, `RopeCollide` and `RopeRadius`, registered with
  `app.property::<Rope>("Rope")`. Swinging on a rope, climbing it or cutting it is the
  game's: change the pins, push points, read where they are. One job, put on the list
  by the first `Rope` after everything else that moves things; a game without one has
  none of the code (the size guard's three programs are byte for byte as they were).
  The first rope adds 34 to 37 KiB to a console program, measured by adding one to
  `quads`, `rally`, `extras` and `walker`; the code that asks the level (12 to 26 KiB
  more) is reached only through `RopeCollide::LEVEL`, so a game whose ropes only hang
  has none of it, and the job names no `Instances` in a query, so a game that draws no
  copies has no code for them. As first written it was 62 to 80 KiB; the guide has the
  table by function.
  Its points never come to rest standing on one another: the first console run found the
  dropped rope asleep with one point 20 cm up, its two segments holding it like poles,
  exactly balanced; such a point now gets a little speed to the side. On a console a
  16-segment rope costs 0.6 ms a frame swinging clear of the level and 0.9 lying on it
  (0.7 and 1.4 before the level's triangles were gathered once a frame for the whole
  rope); asleep, nothing. ([Ropes, chains and cables](docs/rope.md).)
- **`examples/rope`: four ropes.** A bell rope made by a `Rope` property in a level
  written by a script, pushed so that it sways to rest; a cable pinned to a point and
  to an entity; a rope under a trolley a recorded stick drives, let go with a button
  (it falls and lies on the floor) and pinned again; a loose rope that falls over a
  crate and sleeps there. Eighteen checks: pins exact every frame, no rope ever more
  than 8 per cent too long (2.5 per cent asleep), nothing below the floor or inside
  the crate, two ropes with the same parameters the same bit for bit every frame, ten
  frames asleep ask the level nothing, a gust wakes them. 18 of 18 on a console.
- **A chapter on how a game's code runs, and an example that proves it.**
  `docs/lifecycle/` ("How a game runs", thirteen short pages): one frame from start to
  end with a diagram and a table from Godot's `_ready`, `_process`, signals, groups and
  autoloads to what is written here; startup systems; update systems and their order;
  states (`OnEnter`, `OnExit`, `OnTransition`, when a change takes effect, cleaning
  up); sub-states, pausing and computed states; setup and teardown of one object
  (hooks, `Added`, `RemovedComponents`, observers); messages and observers; commands;
  the engine's place in the frame (where a game's system goes for each need); time and
  the fixed frame; levels in the cycle; recipes. Every page has a smallest snippet,
  code quoted from an example, and a table "Try changing" whose rows were each tried by
  making the change and running the example. `examples/lifecycle` is a tiny game with
  states that writes down the order in which its systems, state schedules, hooks,
  observers and messages run, shows it on screen, and compares chosen frames line by
  line with what they must be (29 checks on a PC and in a browser).
  `examples/lifecycle/tests/pages.rs` compiles the pages' small snippets and fails if a
  Rust snippet in the chapter is neither there nor in an example
  (`cargo test -p lifecycle --test pages`). No engine code changed. **Not run on a
  console yet.**
- **A world in tiles (`Tiles`).** A resource: `Tiles::new("Tile_{x:02}x{y:02}", 512.0)`
  loads the tiles (each an ordinary `LVL_`/`COL_` level, exported around its middle)
  around the point given to `center_on` each frame, a part at a time within a time
  budget (4 ms unless set), nearest first, and gives back those too far away, in any
  order. Which tiles: a rectangle (`around`, `around_xy`) or a load radius. Names by a
  pattern (`{x}`, `{y:02}`, with `origin` and `flip`) or a function (`named`); `limits`;
  a missing file is the sea. `tiles.collision(&scenes)` answers rays, sweeps, the ground
  and a `Character` across every loaded tile as one level; `tiles.ledges()` holds every
  tile's grab points, without the false ones along tile edges (`seam_margin`). Messages
  `TileLoaded` and `TileUnloaded`; `TileCoord`; counters in `TileStats`. Memory in fixed
  slots: every tile and prop slot has its own stretch of video memory taken once, and the
  heap each keeps is measured against a budget (`tile_budget`, `prop_budget`). Guide:
  [Large worlds](docs/tiles.md); example `fields`. On a console it has run only with
  files through the network.
- **Objects spawned and props loaded by distance.** Inside loaded tiles (or one level,
  `Tiles::level(name)`), each top-level object is spawned within the spawn radius
  (100 m unless set) and despawned beyond it, and each prop a `PropSpawn` places is read
  within the load radius (or `prop_radius`) and given back beyond it, with a margin
  (`hysteresis`, 8 m) and a few each frame (`spawns_per_frame`), nearest first. Blender
  properties `SpawnRadius` and `LoadRadius` set one object's own. Messages
  `PieceSpawned` and `PieceDespawned` with the object's number. Example `streaming`.
  Not run on a console.
- **Props in versions by distance.** `PROP_<name>`, `PROP_<name>_LOD1`,
  `PROP_<name>_LOD2` ... (any number) are drawn by distance (`lod_distances`,
  `prop_lods`, or the object's `PropLodDistances` property), with a margin so a version does
  not flicker, and only the versions near their distance are in memory; beyond
  `lod_hide` (or `LodHide`) nothing is drawn or loaded. A version not in yet is stood in
  for by the nearest one that is. Example `lod`. Not run on a console.
- `Lod` takes any number of meshes, and `Lod::hide_beyond(distance)` draws nothing
  beyond the last one; `Lod::textures` gives each mesh its own texture, swapped with
  it. From Blender names, `Rock_LOD1` to `Rock_LOD31`, each with its own material's
  texture (the converter's smaller ones), and a `LodHide` property work.
- `Scenes::keep_ledges()`, then `Scenes::ledges(level)` or `Ledges::of_level`: a
  loaded level's grab points, read with the level instead of reading its `COL_` file
  again (`Ledges::load` still works). A game that never calls `keep_ledges` has none
  of this code.
  `Ledges::translate` and `Ledges::drop_along_square`.
- **Draw distance.** `DrawDistance { distance, hysteresis, from, flat, every }`, a
  resource: nothing 3D farther than `distance` metres from the camera (or from an
  entity or a point, `DrawFrom`) is drawn. It stays spawned and goes on moving,
  animating and colliding; only its drawing stops, before any of its corners are worked
  on. `DrawWithin { distance, radius }` on an entity is its own distance (farther for a
  landmark, nearer for clutter, `DrawWithin::ALWAYS`), for it and everything under it;
  without the resource only what carries one is limited. From Blender: the custom
  property `DrawDistance` (metres, 0 for always) with `DrawRadius`, registered with
  `app.property::<DrawWithin>("DrawDistance")`. The distance is measured to the nearest
  point of a mesh's ball, never to its origin, so a large mesh the camera stands on is
  at distance 0. What is too far carries the marker `OutOfDrawRange` (readable with
  `Added`, `Without`, `RemovedComponents`) and nothing else: the game's own `Hidden` is
  never touched. A thing leaves a little past the distance and returns a little inside
  it (`hysteresis`, a tenth), each thing can be looked at once in `every` frames, and
  what is spawned out of range is never drawn first. Covered: meshes, each copy of an
  `Instances`, billboards, blob shadows, 3D emitters; not lights. With
  `.resting_skins()` a skinned mesh out of range is not bent to its bones either, while
  its animation goes on. `DrawDistanceStats` counts what was left out. Two jobs,
  enlisted by the first `DrawDistance` or `DrawWithin`: a game with neither has none of
  this code. (`docs/draw-distance.md`.) **Not run on a console yet.**
- **Large meshes cut into pieces by the converter: `DrawCell`.** A mesh is drawn whole
  or not at all, so one ground of 512 m is always drawn whole. With `DrawCell` (metres;
  a custom property of the object, `DrawCell` in `assets/lod.toml` for the game, a
  folder or a file, or `--draw-cell`), `tools/gltf2scene.py` cuts a mesh over a grid:
  each triangle goes whole to the square its middle is in, and each piece is a mesh of
  its own that the draw distance and the edge of the view leave out by itself. Nothing
  is cut through and nothing is added. Left whole: meshes with bones, animated objects,
  objects with levels of detail, and a mesh no larger than one square. 0, the default,
  cuts nothing, and files converted before come out byte for byte the same. The build
  prints the pieces and their triangles. `Mesh::ball()` gives a mesh's bounding ball.
- **`examples/draw-distance`.** A camera flies 400 m across a ground of 512 m with a
  draw distance of 60 m: 23 checks. Looking along the ground from one end, the frame has
  8,701 triangles with the ground whole, 1,416 with pieces of 64 m, 655 with 32 m and
  510 with 16 m (without a draw distance: 11,701, 9,831, 8,793, 8,354). In flight every
  mesh out of its range is marked and none in range is, the piece under the camera is
  always drawn, and a frame has 407 to 679 triangles from one end to the other. Movers
  and an animated, skinned reed go on while not drawn; hovering at the edge changes
  nothing; distances of an entity's own hold both ways, from code and from Blender;
  what the game hid stays hidden in range. **Not run on a console yet.**
- **Kinds: what an object from Blender is, said once in Rust.** A kind is a type
  (`impl Kind for Guard`: `NAME`, `FIELDS`, `setup`, `systems`, `info`), added with
  `app.add_kind::<Guard>()`, or a closure (`app.kind("Crate", fields, |entity, fields| ..)`).
  Every object whose custom property `Kind` names it (`app.kind_property` changes the
  name) is set up by the kind when its scene is spawned: `setup` reads the object's
  typed `Fields` and inserts components and children; the kind's systems then run over
  all of them. Kinds and `app.property` rules both apply to an object. `KindOf` marks
  what a kind was built on; a name nobody registered leaves `UnknownKind` and prints a
  line. `commands.spawn_kind(name, transform, properties)` makes one in code, and the
  `Model` component (`Model::prop`, `Model::character`, `Model::collection`) loads a
  prop or character file under an entity, which is how a kind gives an empty its figure.
- **Typed fields.** `Field::number`, `whole`, `switch`, `text`, `multiline`, `choice`,
  `flags`, `color`, `color_alpha`, `vector2`, `vector3`, `angle`, `direction`,
  `object`, `objects`, `mesh`, `asset` (a prop, character, level, texture, sound,
  music, animation, spawn point or kind by name), `marker`, and `.list()`; read with
  `fields.number`, `choice` (an index), `flags` (bits), `color`, `vector3`, `list`,
  `entity`, `entities`. `Value` gains `numbers`, `color`, `color_alpha`, `vector2`,
  `vector3`, `flags` and `list`. A scene file still holds only numbers and text: a
  colour or vector is the text of its numbers, a reference the other object's name.
  A `vector3` or `direction` is written in Blender in Blender's axes (z up) and turned
  to the game's (y up) by the converter, as an object's place is.
  `app.property_object` and `app.property_objects` turn a property that names other
  objects of the scene into a component made from their entities.
- **Copies of a prop may change its values.** The properties on a `PROP_` collection's
  root object are the defaults of every copy; a property on a copy's marker that the
  prop also has (on its root, or as a field of its kind) is that copy's value and
  reaches the root's `Properties`, components and kind. A value comes from the copy,
  then the prop's root, then the game-wide `app.property_default(name, value)`, then
  the field's declared default. A rule whose component the prop's value made and the
  copy's value does not (`from_property` gives `None`) leaves that copy without it. The
  same holds for a scene spawned under an entity with `Properties` (a `Model`) and for
  a prop that arrives later under its marker (streamed by `Tiles`).
- **`Ready`, bottom-up.** A scene's objects are spawned parents first and get their
  property rules at once; when all exist, each copy's prop is settled first, then
  references are found and kinds built, and `Ready { root, scene }` is sent (the root
  also gets `SceneReady`): a copy's before its level's, a level's before its
  `LevelLoaded`. Done by two observers that the first registration adds; a game that
  registers nothing has none of it, and the loader itself is unchanged.
- **`Spawner`: a place that makes objects of a kind over time**, bots mostly (a bot is
  a kind whose setup adds `MoveIntent` and the game's own state).
  `Spawner { kind, count, every, max_alive, radius, respawn }`, from Blender the
  property `Spawner` with `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive`, `SpawnScatter`
  and `SpawnRespawn`; the spawner's other properties are handed to each one it makes.
  `Spawned` and `SpawnedGone` messages, `SpawnedBy` on what it made, `made`, `gone`,
  `alive()` and `finished()` on the spawner. One job, enlisted by the first `Spawner`.
  A spawner whose kind is not registered makes nothing: it gets `UnknownKind` itself,
  with one printed line, and begins if the kind turns up.
- **The list of a game's kinds and properties, written from its Rust code.** Every
  `./x` build of a game that registers kinds or properties first writes
  `assets/properties.json` when the registrations changed (`./x props <game>` does only
  that; `--no-props` skips it): the game is built for the PC with the new cargo feature
  `describe` and run with `PS2_PROPS=<file>`, and the result is joined with the
  engine's own table, `tools/engine-properties.json` (69 properties, with types,
  ranges, groups and which branch brings those not merged yet). Descriptions
  (`.about`, `.range`, `.step`, `.unit`, `.group`, `.renamed_from`, `KindInfo` with a
  shape, colour and model) are compiled only with `describe`: nothing of them is in a
  game. If the step cannot run it says so and keeps the old file.
- **The converter checks custom properties against that list.** An unknown name is a
  warning with the closest known name, a renamed one says its new name, a wrong type,
  a value out of range, a choice that is not offered, a reference to an object the file
  does not have are warnings; a `Kind` (or `Spawner`) the game does not have is an
  error that stops the build, or a warning with `unknown_kind = "warn"` under
  `[package.metadata.ps2]`. Without the file nothing changes. A list of numbers on an
  object (a colour, a vector) is now kept, as text, where it used to be left out; a
  pointer to another object is kept as its name.
- **Collection instances as copies of a prop.** Blender exports an instance as an empty
  with a full copy of the collection's objects under it and nothing that names the
  collection. An empty that says so itself (`PropSpawn`, or `InstanceOf` with the
  collection's whole name; the add-on writes both) loses that copy in the converter,
  with the meshes and materials nothing else uses, and the game spawns the shared prop.
- **A Blender add-on: one panel for everything a game reads from a .blend**
  (`tools/blender/bevy_ps2_props`, Blender 4.2 and later, plain Python;
  `tools/blender/build-addon.sh` makes the zip). It finds the game's list by walking up
  from the .blend and reads it again by itself when a build rewrites it. For the
  selected objects: the kind as a dropdown, the kind's fields and the engine's
  properties under folding headings with an editor for each type (number with range,
  step and unit, checkbox, text, choice, flag toggles, colour, vector, angle in
  degrees, pickers for objects, props, levels, files, animations, spawn points and
  kinds, lists), the value that applies to an unset field and where it comes from,
  reset, search, wrong or unknown properties in red with the name meant; roles from
  collection names with buttons; the converter's level-of-detail settings as rows with
  their sources and a preview; the material's settings read-only. For the file: one
  export button, a check of the whole scene whose entries select their objects, and
  "Fix renamed". In the 3D view: distances as rings, references as lines, kinds as
  labels, and Add → bevy-ps2 → a kind. It writes only ordinary custom properties.
  `tools/blender/test-addon.sh` drives it in a Blender without a window, through export
  and conversion (not in CI: the CI machines have no Blender).
- **Properties that name other things: `app.property_in_scene`.** A rule that waits
  until every object of the scene exists (`FromScene`, with `InScene` to find objects
  by the names they have in Blender), for a component that names another object or
  needs the world to be made. The engine's components that were "not yet from a
  property" are made this way now: `Hurtbox` (its owner), a `Hitbox` with
  an owner (`HitOwner`), a `LineOfSight` that looks for one object (`LookFor`),
  `SpringFollow` (`Follow`, keeping the offset the two objects have in Blender),
  `Follow2d`, `FollowCamera` (`CameraDistance`, `CameraHeight`), `MoveRelativeTo`,
  `WalkOn`, the sounds on a hit, an animation event and an overlap
  (`SoundOnHit`, `SoundOnEvent`, `SoundOnEnter`: a sound file by name,
  loaded once however many objects name it), the bursts (`BurstOnHit`,
  `BurstOnEvent`: the emitter's object), and `FlashOnHit` (a colour; it goes on every
  mesh under the object). By plain rules: a box-shaped `Hitbox` (`HitHalf`), a timed
  `HitboxWindow` (`HitboxFrom`, `HitboxTo`), `DespawnWhenFinished`. Each has a unit
  test, a row in docs/BLENDER.md's table and an entry in the list the add-on reads;
  `examples/workflow` uses `LookFor`. A game that registers none has none of the code
  (`hello`, `quads` and `rally` are the size they were). **Not run on a console yet.**
- **The engine's table of properties is complete for hits, senses, characters and
  reactions** (`tools/engine-properties.json`, 117 entries, none marked as waiting for
  a branch), and `tools/check-docs.py` now reads every `impl FromProperty` and
  `impl FromScene` of the engine, however it is written. In Blender's 3D view the
  add-on draws a viewer's range and cone, a hit area's capsule or box, and a ground
  probe's line down.
- **Collections inside collections: the rule, and a check.** Blender's exporter writes
  a collection with every object of the collections inside it. A plain collection
  inside a level is tidiness and nothing else; a `PROP_`, `CH_`, `COL_` or `DEV_`
  collection inside a level is exported into the level's file as well.
  docs/workflow/addon.md states it with an Outliner picture; the add-on's Role
  line follows it ("In LVL_City (through Street)"), and **Check scene** warns about
  each nesting that will not do what it looks like. The add-on's test exports every
  case and reads the files.
- **A kind's place in the frame, measured.** `examples/workflow` records when a lamp's
  kind is set up and what the frame's `Update` can read: all in the frame the level
  arrives in, the setup before `Update`. docs/lifecycle/objects.md has the kinds
  section it was waiting for, and docs/lifecycle/engine.md's table the row; the
  workflow pages point there instead of keeping a second account.
- **`examples/workflow`.** A yard made by `make-assets.py` as Blender would export it:
  the kinds `Guard`, `Crate`, `Lamp` and `Door`, one file each; a prop with defaults on
  its root and two copies, one with values of its own; a door that names another
  object; a spawner; the guards' figure a character with bones (`CH_Guard`, made by the
  script, with `Walk` and `Idle`), every guard animated by its own player; every type of
  field used by some kind; a second level with a mistake in every object. 38 checks.
  **Not run on a console yet.**
- **Docs: `docs/workflow/`**, twenty-seven short pages from "From Godot to Blender +
  bevy-ps2" (what each Godot idea is here) through kinds, when code runs, a page for
  each field type, copies, the order, spawners, the list file and the checks, to the
  add-on's panel part by part, with pictures of the panel made by
  `tools/doc-shots/run.sh`. `tools/check-docs.py` now also fails when a property the
  loader, the converter or an engine component reads is missing from
  `tools/engine-properties.json`, or the table lists one the Blender guide lacks.
- **Custom properties become components of the game's choosing.** A game says once
  which Blender custom property becomes which component: `app.property::<T>("Name")`
  for a component that implements `FromProperty` (made from the property's value and
  the object's other properties), or `app.property_with("Name", function)`. Every
  entity later given its `Properties` (each object of a spawned scene, or by hand) gets
  the component, so systems find objects by query and what they do is set in Blender.
  `Value` gains `number()`, `text()` and `is_on()`, `Properties` gains `get()`. The
  converter already kept every custom property; the built-in ones work as before. One
  observer, added by the first registration: a game that registers none has none of
  this code. (`docs/BLENDER.md`, "Your own properties as components".)
- **Aim assist by property.** `AimTarget { priority, offset }` on whatever may be
  aimed at (from Blender: the property `AimTarget`, a number for the priority, with
  `AimHeight`), `AimAssist { assist, from, priority, stick, level }` on the camera or
  any entity that aims, and its `AimHelp { turn, slow, target }` written every frame
  from every entity with an `AimTarget`: no list of targets anywhere. A higher priority
  wins inside the cone (`priority`, 1 by default), and the target that helped last
  frame keeps a lead (`stick`, 0.25) so the help does not flip between two equal
  targets. Removing `AimTarget` stops a target's help; removing `AimAssist` sets the
  help back to none. Underneath, `Assist::help_scored` is `Assist::help` with a bonus
  per target (with no bonus it chooses as `help` does). The job is enlisted by the
  first `AimAssist`. **Not run on a console yet.**
- **`examples/aim-targets`.** A range made by `make-assets.py` as Blender would export
  it, five objects with `AimTarget`, one without; eleven checks: only objects with the
  property are targets and its value is the component's, the game's own `Points` and
  `Team` come from a number and from text, the object without it is never helped,
  priority wins over closeness, stickiness keeps one of two equal targets while the
  view shakes (an entity without it flips every frame), removing either component stops
  the help. **Not run on a console yet.**
- **Input as a component: `PlayerInput`, `ActionState`.** `PlayerInput(port)` on an
  entity says which controller drives it; its `ActionState` is filled before `Update`
  from that port's part of the action map and answers `pressed`, `just_pressed`,
  `just_released`, `value` and `axis` for the entity, plus `held(action)` (seconds
  down, still there in the frame it comes up) and `pressed_within(action, seconds)`
  with `consume` (a buffered press, for jumps and attacks). An entity without a
  `PlayerInput` is written by the game (`press`, `release`, `tap`, `set_axis`,
  `set_value`, `release_all`), from the next frame on, so guards and demos go through
  the same component and the same systems; a `Recording` played on a port reaches
  whatever has that port. Removing `PlayerInput` lets every action go; inserting it
  with another port hands the entity over. `Actions`, `ActionMap` and the fixed
  keyboard layout are unchanged. New file `action_state.rs`; a game without the
  components has none of the code (`hello`, `quads` and `rally` pass the size guard).
  Guide: docs/input/more.md, "Input as a component: ActionState". **Not run on a console
  yet.**
- **Characters and players from Blender properties.** `Character` (`Radius`, `Height`,
  `Step`, `Jump`), `MoveIntent` (`WalkSpeed`, `RunSpeed`, `CrouchSpeed`),
  `FaceMovement` and `PlayerInput` (the property `Player`, 1 or 2) implement
  `FromProperty`: `app.property::<Character>("Character")` and the like make them from
  custom properties. `MoveFromAction`, `MoveRelativeTo` and `WalkOn` are not made from
  properties yet. A game that registers none has none of the code.
- **`MoveFromAction`.** `MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH)
  .buffer(0.15)` writes the entity's `MoveIntent` from its `ActionState` after
  `Update` and before the characters are walked: a player on foot with no system of
  the game's, and the same for anything whose `ActionState` the game writes. With a
  buffer, a jump pressed in the air shortly before landing is made on landing; one
  press is one jump. **Not run on a console yet.**
- **`examples/actors`.** Two characters on ports 1 and 2 and a robot the game steers,
  all three by `ActionState` and `MoveFromAction`: no system reads a controller or
  writes a `MoveIntent`. 16 checks, played by two `Recording`s: each port moves only
  its own character, a press held ten frames is `just_pressed` once and `held` says
  ten frames' time, the buffered jump is made and the unbuffered one lost, a character
  whose `PlayerInput` is removed stands though its stick is pushed and then walks with
  the other player's controller. **Not run on a console yet.**
- **Line of sight by component: `LineOfSight`, `Seen`, `SightChanged`.** An entity
  with a `LineOfSight` looks for a target: one entity (`LineOfSight::of(player)`) or
  anything whose collider is on some layers (`of_layers(ENEMY)`, the nearest it can
  see, kept for as long as it sees it). The fields are the question: `range`,
  `half_angle` (a cone about the entity's −z; π is all round), `eye_height` and
  `target_height`, `every` (looks once in so many frames, the viewers taking turns so
  that the lines are spread over the frames), `memory` (seconds a lost target is still
  remembered) and `blockers` (collider layers that block as the level's walls do). The
  answer is in the entity's `Seen { target, point, distance, seconds_since }`, written
  only when it is different; `SightChanged { viewer, target, visible }` is sent only
  when `Seen::target` changes, so a memory holds the message back. `sees(level, eye,
  facing, point, range, half_angle)` is the question alone. The message is made known
  by the first `LineOfSight`; a game without one has none of the code (`hello`,
  `quads` and `rally` are the same size as before on the console, and on the web but
  for 5 bytes in `rally`). New file `sight.rs`; guide: docs/sight.md. **Not run on a
  console yet.**
- **`GroundProbe` and `Ground`.** The ground under an entity that is not a
  `Character`: a line straight down into the level each frame, and
  `Ground { found, height, normal, distance }` on the entity, written only when it is
  different. For a crate laid along a slope, a shadow or a marker put on the ground, a
  hovering car. **Not run on a console yet.**
- **`SpringFollow` and `spring_toward`.** An entity's `Transform` follows another's
  place plus an `offset` (in the world's axes, or the target's with `relative`) on a
  spring: `stiffness`, and a `damping` where 1 is the engine's critically damped
  `Spring`, less swings and more creeps, each by the exact solution so that it is the
  same at any frame rate. For a drone, a pet, a floating marker, a camera of the
  game's own. `spring_toward` is the arithmetic on a `Vec3`. New file `follow.rs`;
  guide: docs/camera.md, "Following on a spring". **Not run on a console yet.**
- **`Follow2d`.** The `Camera2d` follows an entity: a dead zone (a box the target moves
  in without the picture moving), a top speed, limits and an offset on the screen.
  Guide: docs/camera.md, "A 2D camera that follows", and docs/2d.md. **Not run on a
  console yet.**
- **Viewers and probes from Blender properties.** `LineOfSight` (a layer mask, with
  `Range`, `Cone`, `EyeHeight`, `Memory`, `Every`, `Blockers`) and `GroundProbe` (the
  reach, with `Lift`) implement `FromProperty`. A `LineOfSight` that looks for one
  named object, and following by name, are not made from properties yet.
- **`examples/guards`.** A state machine made of one component, the pattern for
  per-entity behaviour: `enum Guard { Patrol, Chase, Search, Return }`, changed in one
  system by `SightChanged`, a `Delay` and arriving; entered through `Changed<Guard>`;
  acted out through `MoveIntent`. Round it a sentry that looks for a layer and is
  blinded by a wall, eight cameras that take turns to look, a drone on a spring with
  its shadow from a `GroundProbe`, a crate laid along a slope and a radar scrolled by
  `Follow2d`. 21 checks, played by a `Recording`. **Not run on a console yet.**
- **A body on a tile map: `TileBody` and `Move2d`.** A `TileBody { half_size, velocity,
  gravity, max_fall, on }` is a box the engine moves against the solid tiles of the
  tile maps, after `Update`: sideways and then up or down, looking at every cell on
  the way, so no speed passes through a tile (a body at 800 pixels a frame stops at a
  wall one tile thick). `Move2d` beside it is what the body wants, written by the game
  for a player or by its own logic for anyone else: `wish`, `jump` (taken by the
  engine), `jump_held`, `drop_through`, and as fields `speed`, `jump_speed`, `coyote`
  (a jump still made just after an edge), `jump_buffer` (a press just before landing),
  `variable_jump` with `jump_cut` (a tap is a hop), `climb_speed` and `acceleration`.
  With `gravity` zero it is a body seen from above, moved both ways by `wish`.
  `TileKinds` on the map's entity says which tile numbers are one-way platforms and
  which are ladders. `TileContact` (`floor`, `ceiling`, `left`, `right`, `ledge_left`,
  `ledge_right`, `ladder`, `climbing`) is written only when it is different, for
  `Changed<TileContact>`; the messages `TileJumped`, `TileLanded { speed }` and
  `TileBumped { side, tile, map, cell }` tell of the moments. `sweep_tiles` is the
  move as a plain function (`TileSweep`, `TileHit`, `TileSide`). One job at the rank
  `MOVE`, enlisted by the first `TileBody`, which also makes the messages known: a
  game without one has none of the code (`hello`, `quads` and `rally` are byte for
  byte the size they were). `TileMap::blocked` is unchanged. New file `tile_body.rs`;
  guide: docs/2d.md, "A body on a tile map". **Not run on a console yet.**
- **`examples/platformer`.** A level of tiles made in code and no question to the map
  in the game: a hero by the controller (up through a plank, a tap and a held jump,
  down through the plank, a jump four frames after the edge of a pit, a press before
  landing, a ladder and its top, a drop, a post), an enemy that turns at a post and
  at the pit, a crate, a stone and a dart that are stopped at any speed, and a bug in
  a second map seen from above. 23 checks, played by a `Recording` on a clock of
  1/50 s a frame, so the same on PAL and NTSC. **Not run on a console yet.**
- **Characters moved by components: `MoveIntent`.** The game writes what a character
  wants (`wish`, a stick's two numbers; `run`, `jump`, `crouch`; the three speeds are
  fields) and the engine crouches and walks it on the level, after `Update` and before
  the cameras. The same component for a player (copied from the controller) and for
  anyone else (`go`, `head_for`, `stop`), on any number of entities; it brings a
  default `Character` with it, or uses the one beside it. `MoveRelativeTo(camera)`
  reads the stick relative to where a camera has been *told* to be (a `FollowCamera`'s
  place round its target or its `yaw`, a `FirstPerson`'s `yaw`), not its eased
  `Transform`; `FaceMovement { turn_speed }` turns the entity the way it goes.
  `CharacterState` (`Idle`, `Walking`, `Running`, `Crouching`, `Rising`, `Falling`) is
  written only when it is different, for `Changed<CharacterState>`; the messages
  `Jumped`, `Landed { speed }` and `HeldAtLedge` tell of the moments.
  `Character::walk` and `crouch` are unchanged underneath and stay public: a game that
  calls them itself, or has no character, has none of the new code (`hello`, `quads`
  and `rally` pass the size guard). New file `motor.rs`; guide: docs/collision.md,
  "Moving by intent". **Not run on a console yet.**
- **`WalkOn(level)`, `collision_for` and `register_message`.** Which level an entity
  walks on is found by itself (the level in play, or the one scene with collision)
  and said with `WalkOn` when several are loaded; `collision_for(world, walk_on)` is
  that lookup for a job of your own. `register_message::<M>` makes a message known
  from a component's hook, so the three messages above cost nothing in a game without
  a `MoveIntent`. A new job rank, `MOVE`, runs after animations and `Rotate` and
  before the cameras.
- **`examples/motor`.** Three characters and no call to `walk` in the game: a player by
  the controller (a beam, crouching, stairs, a ledge, a jump off it, the stick relative
  to a camera swung round), a patrol that walks a ramp, drops off its end and runs
  back, and a hopper that asks to jump every frame. 16 checks, played by a
  `Recording`: the states seen once each and in order through
  `Changed<CharacterState>`, the messages counted, a `Character` without an intent
  left alone. **Not run on a console yet.**
- **Hit areas, damage and projectiles, by components.** A game sets components and
  reads messages; it asks no hit query and counts no targets itself.
  - `Damage { amount, kind, knock }`: three numbers carried by whatever hits, given no
    meaning by the engine; `Hurtbox` (a part of a body: whose); the message `HitLanded`
    for every hit. `HitGate { key, sends }`: a number and a function of the game's,
    asked before a hit is sent when both sides have one. (Health, dying, teams and the
    scale of a part are the rules library's.)
  - `Hitbox`: a capsule, ball or box in its entity's own space that follows the entity
    (a blade, a child of a bone). While `active` it is swept from last frame's place to
    this frame's (the paths of its ends and up to `sweep` shapes between), so a fast
    swing does not pass through a thin target; each target is hit once until it is
    switched off and on again. `HitboxWindow` switches it: between two animation events
    (`hit_on`, `hit_off`, any names) or for a stretch of time after `start()`.
  - `Projectile` (velocity, gravity, radius, life, damage, filter; `OnHit::Stop`,
    `Pierce(n)` or `Bounce(keep)`), moved as a swept ball against the level and the
    colliders; `ProjectileStopped` says where it ended. `Launch` on a muzzle fires one;
    a `Magazine` beside it reuses rounds made once, hidden while they wait.
  - `Shoot` on a muzzle: a shot that arrives at once; `Shot` says where its line ended.
  - `AimProbe` on a camera writes what is under the middle of the screen to `Aimed`.
  - `InLevel(SceneId)` names the level whose walls they meet, for a level made in code.
  - With the `debug` feature: `draw_hit_areas`, `DebugDraw::hitbox` and `::projectile`.
  - From Blender: `Hitbox` and `HitboxWindow` implement `FromProperty`, so
    `app.property::<Hitbox>("Hitbox")` and the like make them from custom properties
    (`HitLength`, `Damage`, `DamageKind`, `Knock`,
    `Mask`; `HitboxWindowOff`). `Hurtbox` and the projectile components are not made
    from properties yet.
  Each job is enlisted by its component's `on_add` hook and the messages are registered
  there too, so a game without these components has none of the code (`hello`, `quads`
  and `rally` are within the size guard; registering their messages in the plugin
  instead made `quads` 49 KB larger). A system that reads one of the messages before
  the first such component exists adds `app.add_message::<...>()`. New guide:
  [Hits](docs/hits.md). **Not run on a console yet.**
- **`examples/hitboxes`**: a figure made by the Blender pipeline whose blade hurts only
  between the two events of its "Slash" animation; dummies in the arc (hit once a
  swing; one dies on the third, one is safe for a second and a half after each hit), in
  the follow-through and behind (untouched); and a blade turned 50 degrees a frame
  whose swept hit area finds a 4 cm post that an unswept one misses. 12 checks. **Not
  run on a console yet.**
- **`examples/projectiles`**: six lanes: balls that stop at a target (three from a
  magazine of two rounds, past a friend of the muzzle's team), go through two targets
  and stop at the third, stop at a wall, are lobbed over a low wall and bounce to rest;
  shots that arrive at once and stop at the wall. 17 checks. **Not run on a console
  yet.**
- **Animation from a state machine.** `AnimateByState<S>` goes on a character beside a
  state component `S` of the game's own (an enum: `Idle`, `Walk`, `Run`,
  `Jump { .. }`) and is a table from each state to an animation: by name or number,
  with a speed, repeating or once, and the seconds the change takes (`StateClip`). The
  game only writes the state; when it becomes another, the animation is cross-faded
  with the entity's `AnimationBlend` (0.2 s unless set), or switched at once without
  one. Writing the same state again restarts nothing. `StateKey` gives a state its
  number, so a state that carries data decides what counts as a change. `pace`, a field
  the game writes, scales the speed of `paced()` entries (a walk that keeps up with the
  ground). A table with `on_layer(slot, mask)` drives a layer of the entity's
  `AnimationLayers` instead of the whole body, so a second state machine (aiming or
  not) animates the upper body over whatever the legs do. A change during a cross-fade
  starts from whichever of the two animations has more than half the weight.
  `SpriteAnimByState<S>` is the same for a `SpriteAnimation`: a table from a state to
  frames of the sheet (`StateFrames`), shown in the frame the state changes. Jobs made
  for each state type a game uses; a game that uses neither has none of the code.
  **Not run on a console yet.**
- **`examples/states`: two state machines and their tables.** A figure made by a script
  (animations Idle, Walk, Run, Jump and Aim) with a `Move` and an `Upper` state written
  from the controller and nothing else; a twin without the upper state; a sprite on the
  same `Move`. Fifteen checks, played by a `Recording`: every state plays its
  animation, nine changes begin nine cross-fades though the state is written every
  frame, each fade lasts its set time within a frame, the paced walk plays at its pace,
  the jump plays once and holds, the upper-body state never moves a bone outside its
  mask, and the sprite shows a new state's first frame in the frame it changed. **Not
  run on a console yet.**
- **Aim assist.** `Assist::help(eye, yaw, pitch, targets, level, seconds)`: a target
  near the middle of the screen draws the aim onto itself, a share of the angle each
  frame (never past it), and the stick turns more slowly over it. Every number is a
  setting with a default: `cone` (0.12 radians), `pull` (6 a second), `slow` (0.6),
  `reach` (50 m) and `prefer` (`AssistPrefer::Centre`, the target nearest the middle,
  or `Nearest`, the nearest in metres). A plain function on the angles a camera is
  *told* to have, so it works with any camera, keeps nothing and allocates nothing;
  with a level, a target behind a wall does not pull. It answers an `AssistHelp` (a
  turn, the stick's slow-down, which target). `FollowCamera::assist` does the same from
  where a `FollowCamera` is told to be, in its own `yaw` and `pitch`. Measured from an
  eased view instead, the pull overshoots and swings: a unit test runs 300 frames of an
  eased camera and the gap only shrinks. `examples/targets` uses it while aiming, with
  two new checks. A game that does not call it has none of its code. **Not run on a
  console yet.**
- **`examples/aim`: aim assist on its own.** A view turned with the right stick (the
  mouse on a PC), five targets near and far, one of them behind a wall; ✕ switches the assist
  on and off, □ switches `prefer` between `Centre` and `Nearest`; which target helps,
  the turn and the stick's slow-down on screen. Ten checks, played by a `Recording`:
  outside the cone nothing moves, inside the view closes every frame and never passes,
  the walled target never pulls, `Centre` and `Nearest` pick different targets from
  the same place, with the assist off nothing moves. **Not run on a console yet.**
- **The web test's frame limit is a setting.** `tools/web-test.mjs` still gives a game
  3000 frames by default; `test_frames = N` under `[package.metadata.ps2]` in the game's
  `Cargo.toml`, `PS2_TEST_FRAMES` in the environment, or `--frames N` give it more, for a
  self-test that plays longer. When it gives up it says after how many frames.
  ([Testing](docs/testing.md#a-longer-self-test-on-the-web).)
- **Level flow by components and messages** (`level_flow.rs`, beside `Levels`, which
  is unchanged). A door is a trigger with `LevelExit { to, at }`; who may use it
  carries `Traveller`; when the two begin to overlap the engine switches the level
  and puts the traveller on the named spawn point. `PlaceAtSpawn(name)` puts any
  entity on a spawn point of the level in play, at once or when the next level
  arrives (`PlaceAtSpawn::first()`: the level's first). With the `LevelFade` resource
  and `UiPlugin` the change happens behind a fade. What is going on is a resource to
  read, `LevelPhase` (`Idle`, `FadingOut`, `Loading`, `FadingIn`, always in that
  order), and four messages: `LevelPhaseChanged`, `LevelLoaded { level, scene, root }`,
  `LevelUnloaded { level }` and `LevelExitTaken { exit, traveller }`; they are sent
  for a switch the game asks for with `Levels::switch_to` too. The engine still does
  not depend on `bevy_state`: a game maps the phase to its own `States` in one system
  (the guide shows how). In Blender a door is an object with `Trigger`, `LevelExit`
  and `SpawnAt` properties, read with `LevelExit::from_properties`. One job, put on
  the list by the first `LevelExit` or `PlaceAtSpawn` or by `LevelFlowPlugin`; a game
  that names none of them has none of the code. It runs in `PreUpdate`, right after
  `Levels`' own job, so a level's things are on their spawn points the frame it
  arrives and `Update` reads the messages the same frame. ([Levels and
  loading](docs/levels/flow.md#level-flow-by-components-and-messages).) **Not run on a
  console yet.**
- **`examples/doors`: level flow on its own.** Two small levels made by a script as
  Blender would export them, a door in each; a recorded stick walks a character hall,
  yard, hall, yard. Thirteen checks: each door fires once and only for the
  `Traveller` (a cart in the doorway does nothing), the phases and a game-side
  `States` enum go in order, each level goes while the fade covers the screen,
  `LevelLoaded` and `LevelUnloaded` name the levels in turn, the player stands on the
  spawn point each door names. **Not run on a console yet.**
- **Reactions, by components**: what a thing does when something happens to it, with no
  system of the game.
  - Sounds: `SoundOnHit`, `SoundOnEvent { event, .. }` (an animation
    event by name: footsteps, swings) and `SoundOnEnter` (something begins to overlap
    its collider). Each plays a `Cue { sound, volume, pitch_spread, group, priority }`
    and counts in `played`.
  - Particles: `BurstOnHit` (from the point of the hit, thrown along its normal),
    and `BurstOnEvent` (where the figure is, or `at` a foot). They burst
    an `Emitter` entity that is made once and shared; nothing is spawned or allocated
    for a burst. `burst_at(&mut emitter, count, point, along)` is the same for a game's
    own bursts.
  - `FlashOnHit { color, seconds }`: the entity's `Mesh3d`, `Quad` or `Sprite` in
    another colour for a moment, then the old one back.
  - `DespawnWhenFinished` for a one-shot
    `SoundEmitter`, `Emitter`, `SpriteAnimation` or `Delay` (or any component with the
    new trait `Finishes`).
  - `HitWhen { side, min_damage, kind }` on the hit reactions: only some kinds of
    damage, only so much or more, or the hits the entity lands (`HitSide::Attacker`).
    Every reaction can answer for another entity with `.of(entity)`.
  Each kind has its own job, enlisted by its component's `on_add` hook; none asks for
  another feature's component, so a game has the code of the kinds it uses only
  (`hello`, `quads` and `rally` are within the size guard). They run after `Update` and
  answer a hit in the frame after it landed. Guide:
  [Hits, section 14](docs/hits/reactions.md#reactions-to-a-hit),
  with short sections in the audio and effects guides. (The push of a hit
  and what a death does are the rules library's.) **Not run on a console yet.**
- **`examples/reactions`**: dummies hit by a swinging blade and by balls that thud,
  spark at the point of the hit, blink and are pushed, and are gone half a second after
  dying; one that answers only fire of 50 or more; a walker made by the Blender
  pipeline whose "Walk" events play steps and puff dust at each foot; a post with a
  trigger that chimes; a sound and a crate that remove themselves. 19 checks. **Not run
  on a console yet.**
- **Ragdolls, ropes and chains: `Ragdoll`, a body of points and sticks.** Moved by
  Verlet's method a fixed step at a time (0.02 s, at most two a frame) and stopped by a
  loaded level's collision; on a character, the points turn the bones of its scene after
  the animations and blends and before `FootIk` and `HandIk` (a new job rank,
  `jobs::SIMULATE`). The body is the game's data, a `RagdollBody`: points with their
  sizes, sticks held exactly or only at a least share of their length, an optional trunk
  held in its rest shape (`RagdollFrame` gives the body's up and across), hinges that bend
  one way (`RagdollHinge`: knees, elbows, any number or none) and the bones the points
  turn (`RagdollBone`: name, the two points, its parent in the table, the line that gives
  its turn, its length). Fixed limits (48 points, 96 sticks, 8 hinges, 16 trunk points,
  24 bones); the body is copied into the component, so it can be constants or made in
  code; no allocation in a step. A game goes limp from the animated pose with a speed
  (`Ragdoll::limp`, `go_limp`; the `AnimationPlayer` is stopped), reads and moves points
  (`points`, `point_mut`, `set_point`, `move_by`), pins them (`pin`: the top of a rope),
  takes the point nearest a line and drags it (`nearest_to_line`, `drag`, `let_go`),
  pulls the body into a pose to get up (`pull_to`) and gives the bones back (`stop`). It
  sleeps once still (`settled`): no cost until woken. Gravity, the shares of speed kept,
  grip, rounds, step, sleep and the drag and pull shares are fields. Measured on a PC
  (Apple M-series, release): 6 µs a step for a 17-point person; thrown down steps
  forty ways it comes to rest in 250 steps (median, 908 the worst), every rigid stick
  within 1 % at rest (0.71 % the worst) and about 5 % off (up to 15 %) while it tumbles.
  On a console a step takes 0.82 ms (5.3 in the first run: every point's questions went
  through all the triangles of a lookup cell; now the level's triangles round the body are
  gathered once a step, and those that cannot be reached are left out). `at_rest` puts
  points exactly where they are asked for, also on the console, whose multiplier can lose
  the last bit of a number times one. Based on the
  ragdoll of the game FFNano, made general, with three additions that let a body come to
  rest on steps: touching points held outside their surface in every round, a grip, and
  a smoothed stillness with extra damping once nearly still. Guide:
  [Ragdolls, ropes and chains](docs/collision/ragdolls.md#points-and-sticks-ragdoll).
- **`examples/ragdoll`**: a figure of boxes (made by `examples/ragdoll/make-assets.py`,
  which also writes its rest points) goes limp at the top of four steps, tumbles down,
  comes to rest, is dragged up by its head with R2 and the right stick, let go, and
  pulled back to its feet with △, where its animation takes over; beside it a chain of
  thirteen points made in code swings down from a pin and hangs, its end on the ground.
  Scripted, 10 checks, passing on the PC, the web and a console.
- **`ps2_rt::float::{add, sub, mul, div}` on every platform**: one FPU instruction each on
  the console, without the call the compiler makes of `a * b` in a loop.

### Documentation
- **The book is chapters by topic.** A chapter explains one topic whole, in the same
  order everywhere: what it is, the smallest code (quoted from an example), the Blender
  side, each Blender property of the topic, the examples that show it with their checks,
  what happens when you change something, common mistakes, costs. New chapters:
  `docs/characters.md`, `docs/climbing.md`, `docs/animation.md`, `docs/ik.md`,
  `docs/aim.md`, `docs/particles.md`, `docs/blender-properties.md`, `docs/measuring.md`
  (their text was in `collision.md`, `models.md`, `BLENDER.md` and `effects.md`).
  `docs/examples.md` (one long page) is gone: every example has a section in its
  topic's chapter, the small games have a page each in `docs/examples/`, and three
  tables list everything with a link to its section: [Examples](docs/examples/README.md),
  [All features](docs/features.md), [All properties](docs/properties.md). Under every
  feature and property is a table "Used in": every example that uses it, with file and
  line, found by `tools/doc-page.py index` in the examples' code and assets; every
  example has the reverse table. Code in the book is quoted from the examples under a
  line "From `examples/...`", and `tools/check-docs.py` fails when it is no longer in
  that file. `tools/doc-page.py example|property|feature <name> --chapter=docs/<chapter>.md`
  starts a section; `tools/check-docs.py` fails when an example or a property has none.
  Every chapter was then written whole against the code: each feature with the smallest
  code quoted from an example, a table "Try changing" whose rows were tried in a run on
  a PC (or name the function that decides), its Blender properties with screenshots of
  Blender, and a tour of each example's source. Long chapters are a head page with a few
  sub-pages (`docs/collision/`, `docs/animation/`, `docs/audio/`, `docs/ui/` and others).
  The eight larger examples have a full tour each in `docs/examples/`.
- **README and docs brought into line with the code.** Check counts as the examples
  run them: `selftest` 28 (it said 25), `vu1test` 20 on a PC and 28 on a console (the
  examples page said 18 and 22), `shades` 1 and `texels` 2 (the README had a dash),
  `lifecycle` 35, `doors` 16, `layers` 10. Console column: `echoes` and `players` are
  "not yet" (they were marked as failed; they have not been run), `bigvram` "not yet"
  (it was empty). The caption under the six pictures no longer says those six have not
  run on a console (their rows say they passed, on 2026-12-18). "Status and limits" names
  version 0.12.0 and no longer lists fog and blend modes as missing (they are there, and
  not yet run on a console). `auto-lod`'s description says 20,160 triangles, as its
  check does; `docs/time.md` starts the console build with `--release`.
- **Without `StatesPlugin`: what happens, and why the engine does not add it.** A game
  that uses Bevy's states adds `bevy_state` and its plugin itself:

  ```rust
  app.add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin)).init_state::<Game>();
  ```

  Left out, the program stops while the app is built, and the message names what is
  missing: "The `StateTransition` schedule is missing. Did you forget to add
  StatesPlugin or DefaultPlugins before calling init_state?". That message is Bevy's,
  so nothing was added for it; a test now keeps the pages' claim true
  (`cargo test -p lifecycle --test pages`). The engine does not add the plugin for
  you: it would make `bevy_state` a dependency of every game and put a schedule and a
  system into games that have no states, and a game without states must cost nothing
  for them. [States](docs/lifecycle/states.md#common-mistakes) says so.
- New guide, [ECS and state machines](docs/ecs-and-state-machines.md), for someone
  coming from Godot or from one big update function: components as data, markers,
  systems over queries; a state of one object (an enum component) and of the whole
  game (a Bevy state), who changes it and when it takes effect; movement and
  animation from state, messages, timers; a bot built in five steps with the whole
  code of each; a table of changes to try, each done by running; code of this
  repository's examples before and after they were moved to components, with what
  each change cost in size; common mistakes. `examples/bot` is the last step
  (14 checks, on a PC at 50 and at 60 frames a second and on the web; **not run on a
  console yet**), and `examples/bot/tests/guide.rs` compiles the earlier steps and
  every other snippet: `cargo test -p bot --test guide` fails if a Rust snippet of
  the guide is in no compiled file. Linked from the book's index and from "How a
  game runs". No engine code changed.
- New guide, [Ropes, chains and cables](docs/rope.md): the smallest rope, the four of
  the example line by line, a table of changes to try with what each one does
  (measured in the example), common mistakes, costs and limits.
- New guide [Hits: hit areas, damage and projectiles](docs/hits.md), linked from the
  collision guide's section on a swept blade.
- Collision guide, section 3b: a swept blade (`hits_in_capsule` along the blade and
  along the path of its tip since last frame, with one `HitOnce` a swing), and aim
  assist.
- A page of the levels guide, [docs/levels/flow.md](docs/levels/flow.md): level flow by components and messages, doors made in Blender,
  and a game's own `States` following `LevelPhase`.
- **Automatic levels of detail in the asset converter.** Give it a high-detail model
  and it makes the console's versions: the top version cut down to a triangle budget
  (2,000 an object by default; 1,000 for `characters/`, 4,000 for `levels/`) with its
  texture at most 256 a side, and any number of coarser versions (`LodLevels`), each
  with its own triangles (a share of the top version or a count), texture side,
  palette colours and distance. They are written exactly as versions made by hand:
  objects `<name>_LOD1`, `_LOD2`, ... with a `LodDistance`, so `lods_from_names` uses
  them as it is; versions made by hand always win, and only the levels missing are
  made. Settings in three places, each over the one before: the engine's defaults, the
  game's `assets/lod.toml` (`[default]`, a table per folder, a table per file), and an
  object's custom properties in Blender (`LodTopTriangles`, `LodTopTexture`,
  `LodLevels`, `LodTriangles`, `LodTextures`, `LodColours`, `LodDistances`,
  `NoAutoLod`). The simplifier (`tools/lod.py`) is Garland and Heckbert's quadric error
  metric with half-edge collapses, in pure Python: seams, open edges and material
  borders kept, bone weights never mixed, deterministic, and remembered between builds
  in `target/assets/.lod-cache/` (20,000 triangles in about 1.5 s, 200,000 in about
  20 s; then a fraction of a second). The build prints each version's triangles,
  texture, bytes and distance, and warns when one is over its target; `--report` lists
  every object's versions. A model under its budget with no `LodLevels` is converted
  byte for byte as before (checked against every example's files). The engine's `Lod`
  takes them all (up to `_LOD31` from names) and shows each version's own smaller
  texture. Guide:
  [Automatic levels of detail](docs/lod.md).
- **Four examples for Blender properties and names that no example showed.**
  `examples/surfaces`: a level whose objects carry `Blend`, `ScrollU`, `ScrollV` and
  `NoFog`; the game checks the components they became and the colours on screen, 21
  checks (2,000 KiB of RAM on the console).
  `examples/fullcolour`: one gradient of 16,384 colours as `gradient.full.png` (kept
  whole, 64 KB of video memory) and as an ordinary `.png` (reduced to a palette, 17 KB),
  side by side, 12 checks. `examples/grabs`: `NoGrab` and `Ledge` on the objects of a
  `COL_` collection decide which edges become grab points; the edges found are drawn,
  15 checks. `examples/lod-props`: `LodTopTriangles`, `LodTopTexture`, `LodLevels`,
  `LodTextures`, `LodColours` and `NoAutoLod` as custom properties of four identical
  urns, read back from what the converter made, 12 checks. All pass on PC and web and
  build for the console (1,602, 2,038 and 2,037 KiB of RAM); none has run on a console.
- **`examples/auto-lod`**: a statue of 20,160 triangles with a 512x512 texture, made by
  a script, cut to 2,000 triangles and three coarser versions (500, 160, 40; textures
  128, 64, 32), and a column whose version made by hand is kept beside one made
  automatically; both slide away and back; each version drawn with its own texture. 9 checks, passing on the PC and the web;
  the converted files are checked by `python3 tools/lod.py --self-test` (also in CI).
  Compiles for the console, **not run on one**.
- **Animation layers: another animation on part of the body.** `AnimationLayers` goes on
  the entity with the `AnimationPlayer` (beside an `AnimationBlend` or not) and holds up
  to `MAX_LAYERS` (8) layers, in slots the game numbers. Each `Layer` plays its own
  animation with its own `time`, `speed`, `repeat` and `in_step`, on the bones of a
  `BoneMask` (`from_bone`: a bone and all under it; `bones`: a list; `and_below`,
  `and_bone`, `except_below`, `all`; any names, matched against the scene once), with a
  `weight` held (`hold`) or eased (`fade_to`, and `speed_to` for the speed, along an
  `Ease`, `SmoothStep` by default). `LayerMode::Override` (default) puts the layer's
  pose in place of what is under it, `LayerMode::Additive` adds its change from the rest
  pose. A layer at weight 0 leaves the pose exactly as it was; only bones something
  moves are written, and only when they change; nothing is allocated per frame once
  every layer has played. A job: a game without `AnimationLayers` has none of its code,
  and players without it are moved as before. **Not run on a console yet.** Guide:
  [More for models](docs/animation/layers.md#animation-layers).
- **`examples/layers`**: five copies of a figure made by `examples/layers/make-assets.py`
  ("Walk", "Aim", "Breathe"); every frame the bones under a mask from "Torso" are the
  "Aim" alone's, the others the "Walk" alone's, a layer at weight 0 is the walk exactly,
  and an additive breath turns the torso about its x axis only; three more copies lose
  their layer (eased out, at once, stopped) and must then be the walk alone exactly. 9
  checks, passing on the PC and the web; compiles for the console, not run on one.
- **Fog on the vector unit.** The two vector-unit programs with fog and moving texture
  points (`mesh_fog.vsm`, `mesh_lit_fog.vsm`) are assembled, and on a console a game
  with a `Fog` now draws its fogged meshes there instead of on the main CPU: the first
  frame with fog loads them (`Vu1::load_fog_programs`, 1.8 KB), behind the two programs
  VU1 always has. Only the `Fog` resource's own job names them, so a game without fog
  does not carry them (`hello` and `rally` did not grow; `quads` grew 512 bytes, see
  below). The fog's colour, start and end are the game's to choose and change at any
  time. A moving texture (`UvScroll`) uses the same programs in a game with fog; in a
  game without fog a console still draws it on the main CPU. **Not run on a console**:
  `console-todo/fog.md` lists what to run there.
- **A model of VU1 for tests** (`ps2-gs`, `src/vu1_model.rs`, tests only): runs the
  assembled bytes of all four vector-unit programs on a PC and compares what they write
  with their Rust references, word for word, with no waits. It gives `mesh` and
  `mesh_lit` the 70 and 82 cycles a triangle a console measured, and the two fog
  programs 73 and 85. `cargo test -p ps2-gs` runs it, now also on CI.
- **`examples/fog`**: nine blocks from 5 to 99.5 metres, the camera's far end at 100; a
  fog from 45 to 95 metres, then one from 10 to 40 in another colour, then none, then
  the thick one under coloured lights. 11 checks (each block against the graphics
  chip's mix for its distance), passing on the PC and the web; links for the console,
  not run on one.
- **Everything documented, and a check that keeps it so.** New pages:
  [Every example](docs/examples/README.md) (all 65: what it shows, a picture, how to run it,
  its controls, its checks, whether it has run on a console) and
  [Settings and environment variables](docs/settings.md) (every option of `./x`, key of
  `[package.metadata.ps2]`, environment variable, option in a web page's address, cargo
  feature and tool option, each in one table with its default). `docs/BLENDER.md` has
  one table of every name and custom property the converter and the loader read, with
  where it goes, its value, its default and the component it becomes, and pictures of
  Blender for the collections, custom properties, exporter and animation tracks
  (made again with `tools/doc-shots/run.sh`). `docs/reference.md` has an "At a glance"
  section (every message, the cargo features, the order the engine's work runs in a
  frame), a `Guide:` link in every entry, and the members that were missing. Every
  public item of `bevy_ps2`, `ps2-rt`, `ps2-gs`, `ps2-pad` and `ps2-audio` has a doc
  comment (about 250 were missing). `tools/check-docs.py` now also fails when an example is
  not in the README's tables and the examples' index, when a custom property the
  loader or the converter reads is not in `docs/BLENDER.md`, or when a cargo feature or
  an environment variable is not in `docs/settings.md`. No behaviour changed.

### Changed
- **Breaking (small):** `CharacterState` has a seventh value, `Driven` (on the ground
  and moved by a `MoveOverride`). A `match` on the state needs an arm for it or `_`. A
  game without a `MoveOverride` never sees it. `grounded()` is true for it.
- **Web `quads` is back under its recorded size.** It had been 202 bytes over since the
  tiles came in, in a game that streams nothing. Of those, 46 are the test in the one
  function every texture upload goes through, for a stretch of video memory set by
  `Tiles` (`Screen::take_blocks`): they stay, since taking them out means a second way
  to upload. The reuse test in the stores, the stores skipping freed places, and the
  two tests for kept grab points in the level loaders cost nothing (each was taken out
  alone and the program measured: the same size to the byte). The other 156 were not
  found. The fix for messages under a pause removed a system of Bevy's from every game,
  which is far more: web `hello` 28329 (+0), `quads` 1615374 (3841 under the recorded
  1619215), `rally` 2105842 (3384 under); console `hello` 208969 (+0), `quads` 1556413
  (1920 under), `rally` 2003909 (768 under). The recorded figures are unchanged.
- **`LevelLoaded` stays until its level goes.** It was dropped after two frames like
  any message, so a reader that only runs while the game plays never saw it: the
  message is written while the level comes in, and play begins a frame or more later.
  It is now kept until the level is unloaded, and each reader gets it once, whenever
  it first runs:

  ```rust
  app.add_systems(Update, greet.run_if(in_state(Game::Playing)));   // gets every level
  ```

  The other three messages of the level flow are as they were. Nothing for a game
  without `LevelFlowPlugin`. `examples/doors` checks it (a reader behind
  `in_state(Game::Playing)`, and never more than one message kept), with a unit test.
  Guide: [Levels: the phase and the messages](docs/levels/flow.md#level-flow-by-components-and-messages).
- **Older examples moved to the engine's components, where that shows something.**
  What each shows, and every check, is as before.
  - `bricks`: the phases (serve, play, lost, cleared) are a Bevy state with a system
    for each and `OnExit` for a new game; the bat's controls are actions on its own
    `ActionState`. The recorded run prints the same line. Larger: 1551 to 1807 KiB on
    the console (a first Bevy state is most of it).
  - `hopper`: no system of the game walks the hopper. A `MoveIntent` and a
    `FaceMovement` do; a script writes the intent, then `PlayerInput` and
    `MoveFromAction` hand it to the controller; the jump sound follows the `Jumped`
    message; `Pickup` and `Goal` are components by `app.property`. It turns at a
    steady rate now, and the water and the gems are judged a frame later. 1961 to
    2239 KiB.
  - `bumps`: what its two triggers mean is a component from a property (`Opens`,
    and a new `Finish` in its scene file). 2004 to 2072 KiB.
  - `gleamway`: the character and the camera are found by marker, not kept in a
    resource; the pond's `Pickup` and `Goal` are components. Its recorded run is the
    same line for line. 3116 to 3185 KiB.
  - `levels`: the character is found by a marker. 2082 to 2084 KiB.
  - Kept by hand on purpose, and saying so in their first comment and on their page:
    `walker` (the example of `Character::walk` itself), `bumps` (its own camera must
    run after the walk in the same frame), `levels` (the example of `switch_to` and
    `progress`; `doors` is the component way) and four things in `gleamway`
    ([docs/showcase.md](docs/showcase.md#what-it-does-by-hand-and-why)).
  - `bricks` and `hopper` passed on a console before this; **neither has been run on
    one since**.
- **Breaking:** `Lod` is no longer `Copy` (it holds a list of any length); it is still
  `Clone`. `Lod::LEVELS` stays, but is no longer a limit.
- **Breaking (small):** `Ledges::iter()` is a plain `Iterator`, no longer an
  `ExactSizeIterator` (`len()` still says how many).
- Levels loaded by `Tiles` use the lookup cell the converter chose for them, whatever
  the game's own setting.
- Release builds compile each crate as one piece (`codegen-units = 1`). Programs are 5 to 7 % smaller (console `rally` 2,163,653 → 2,004,677 bytes, web 2,209,403 → 2,109,226), and a game no longer changes size when a module it does not use is added, which the size guard used to see as up to 10 KB either way. Builds take longer. The size guard's recorded figures are lowered to match. Not measured on a console: the frame's time.
- `ps2_gs::vu1::fog_ready()` is gone: ask the `Vu1` (`Vu1::fog_ready`), after
  `Vu1::load_fog_programs`. On PC and web both do nothing and say yes.
- `examples/vu1test` loads the fog programs and compares them on a console (two checks
  more on a PC, six more on a console).
- `tools/build-vu.sh` runs on a Mac as well (its size count used GNU `stat`).
- A console game with fog grows by the two programs and the code that sends batches to
  them; `quads`, which has scenes and so the moving-texture code, grew by 512 bytes
  (the renderer now decides at run time whether a fogged mesh can go to the vector
  unit).

### Fixed
- **A game that pushes or overrides its characters has the walking job once**
  (`motor.rs`). `MoveOverride`, `MovePush` and `Momentum` brought a second copy of the
  whole job beside the plain one; now the two share it, and what differs is behind three
  function pointers. A message that two components make known is also there once. About
  26 KiB less in such a game; a game with only `MoveIntent` is the size it was.
- **A level may show a character with bones where its kind stands** (`tools/gltf2scene.py`).
  An object with `InstanceOf` = `CH_...` keeps its place and its copy is dropped, but the
  copy's armature stayed, and the build stopped with "a bone is outside the exported
  scene". The armature and its animation events go with the copy now.
- **The Blender add-on exports a collection around its Instance Offset**
  (`tools/blender`). Every file was written around the middle of the .blend, and the
  marker of a copy was moved back by the offset to make up for it: the picture was
  right, but the object of the game (what has the kind, the collider, the place) stood
  far from what was drawn. Now the prop's file is around the offset and the marker where
  the copy stands. A `COL_` collection without an offset takes that of its `LVL_`. A
  file whose collections have no offset is exported as before.
- **`SoundOnEvent` and `BurstOnEvent` set in Blender never did anything.** They waited for
  events of their own object, and events are sent for the figure's root. Without `.of(..)`
  they now answer the events of the figure they are part of, from any object of it; what
  is set in code works as before.
- **The build stopped with `KeyError: 'max'`** at a number below the smallest allowed where
  there is no largest (`Radius` = -1, `HitLength` = -1.2). It warns now, as for the rest.
- **A tile coming in no longer makes a frame late over the network.** On its first
  console run `fields` spent 26.3 ms of one frame loading (`streaming` 11.9 ms, the city
  43.4 ms), against a budget of 4 ms and one part over. Measured: about nine tenths was
  waiting for the network (opening a file 2.9 ms, asking its length 3.4, reading 3 to
  12.5, or 36.6 for 64 KB, closing 1.1, all in one part), the rest the engine's own work
  on whole files. While streaming, each question to the device is now a part of its own,
  a piece is as long as the device answers in 5 ms (4 KB over the network, up to 64 KB
  on a quick device), a question that would end too late waits for the next frame, and
  the engine's own work is cut by the mesh, the triangle, the corner and the pixel (2 ms a
  part at most in the examples; the longest was 13.9). `fields` now loads for 6.1 ms in its worst
  frame, `streaming` for 6.0, on the console through the network. The time from a disc or a
  USB stick has not been measured. What is loaded is the same, a tile's collision takes
  less heap (`fields`: 60,864 B a tile, was 74,232), and it takes more frames: a
  175 KB tile about 40 over the network. New in `TileStats`: `most_device_micros` and
  `most_part_micros`; in `ps2_rt::fs::File`: `seek_end`; in `ps2-image`: `Decoder` and
  `Indexer`. Games without tiles load as before (`hello` and
  `quads` are the same size to the byte; `rally` is 128 bytes smaller on the console, 495 larger on the web). The city's tour waits, with the game's clock
  standing, until the world round its start is in.
  ([What loading costs](docs/tiles.md#what-loading-costs-on-the-console).)
- **A mesh's ball holds its farthest corner on a console too.** The ball by which the
  view, the draw distance and the occluders judge a mesh was a rounding too small there
  (2 millionths of a metre at 22 m), so a camera exactly over a corner of the ground was
  "outside" it. Nothing was left out by it: the ball now rounds outwards.
- **A blast born of a hit gives its target the whole.** Its middle lies on the target's
  surface, and rounding could leave a ten-millionth of a metre between the two: with no
  `inner` radius the target took 29.999998 of 30 on a console.
- **`examples/city` counts its triangles in a view that stands still.** The camera was
  still gliding when the counts with and without fog were taken, and on a console a mesh
  went out of range between the two.

- `tools/ps2-test` gives a silent program 60 s before it calls it hung, as on a PC (it was
  20 s: the test of `streaming` says nothing for 41).
- **`Saves::delete` and `Saves::list` tell the truth on a memory card.** Deleting a save
  that is not there answered `Ok`, because the C library reports success for it with the
  console's own card driver; the engine now deletes through the card's service
  (`ps2_rt::card::remove`), which says `NotFound`. The list could come back empty: the
  I/O processor writes each entry of a folder straight into memory, and ours shared
  its cache lines with other variables; it now has lines of its own. `examples/slots`
  passes its 21 checks on a console.

- **A game at 60 Hz was silent on a console.** The sound driver says that half its buffer
  is waiting before it has been handed anything, more than the three frames kept queued
  at 60 Hz, so it was never handed anything, and a sound never ended
  (`DespawnWhenFinished::sound()` never came). It is started with a hundredth of a second
  of silence now. (`examples/reactions`: 19 of 19 on a console.)
- **The first frames on a console, and those after a slow one, ended without waiting for
  the TV.** `Screen::wait_vsync` forgot one vertical blank that had passed, not all: after
  the drivers had loaded, five frames took 3 to 9 ms instead of 20.
  (`examples/echoes`: 18 of 18 on a console.)
- **2D on a console was a pixel off where a sum came out a hair short of a whole number.**
  A sprite that had walked to 801 was drawn at 800. Less than a 32nd of a pixel short now
  counts as there. (Found with `examples/tiles`; not run on a console again yet.)
- **Debug lines on whole pixels were missing on a console** (`debug.line_2d`, a line
  straight up the middle of the screen): they were a sixteenth of a pixel too thin.
  (`examples/debugs`: 41 of 41 on a console.)
- `examples/cameras` sets a dead zone: a stick at rest turned its first-person camera.
- `./x ps2 <game> --test` tells the game to play by itself, whether or not a controller is
  plugged into the console: `gleamway` used to wait for a player there and its test never
  ended.
- `vu1test` on a console: the reference of the programs with fog multiplies the texture
  point with the console's own instruction, whose last bit differs (28 of 28 checks).
- **A game with property rules and no kinds carried the kinds' code.** Since kinds
  arrived, the first `app.property` brought in what builds a kind (`KindOf`,
  `UnknownKind`), what finds the objects a property names, a remove command for each
  rule's type, and three queries, one of which named `ChildOf` and with it everything
  a hierarchy needs. On the console `bumps` had grown from 2072 to 2149 KiB, `hopper`
  from 2239 to 2329 and `gleamway` from 3185 to 3249. They are now 2114, 2276 and
  3230 KiB (`doors` 2647 → 2626, `workflow` 2601 → 2599, `blast` 2589 → 2566). The list of rules keeps a
  function pointer for kinds and one for references, set by the first use of each;
  the two observers read the world directly; `Ready` is written by a command queued
  last. What a scene gets, and in which order, is unchanged. What remains over the
  size before kinds, about 40 KiB, is what plain rules gained too: a copy of a prop
  may set its prop's properties again, and every scene sends `Ready`. The first rule
  of a game now costs about 106 KiB on the console and the first kind 15 KiB more
  ([Program size](docs/inside/program-size.md#2-the-fix-features-become-jobs)). Not
  run on a console.
- **A game with a draw distance had the draw distance's job twice.** The hook that
  enlists it is named by two components and was marked `#[inline]`, as was the job, so
  both were compiled in two places: 33 KiB twice. They are compiled once now. On the
  console `draw-distance` is 2299 KiB (was 2336) and `city` 3003 (was 3045); the
  city's digest and every check are unchanged. Not run on a console.
- **Billboards and 2D rectangles off the screen were still sent to the graphics chip.**
  A `Quad` or a `Sprite` wholly off the screen cost its four or seven register writes
  every frame, and one far enough off a side **showed up on the other**: the chip's
  coordinates come round again every 4096 pixels, so a quad 4096 pixels to the right
  was drawn in the middle. A billboard off the sides was not drawn, but its texture
  was looked up, it was sorted, and its texture was set on the chip for nothing. All
  three are now left out as soon as their rectangle is known, before anything else is
  done for them, and counted: `FrameStats::profile.culled_2d` and
  `culled_billboards`, beside `culled_meshes`.

  ```rust
  fn report(stats: Res<FrameStats>) {
      let skipped = stats.profile.culled_2d + stats.profile.culled_billboards;
      println!("{skipped} things were off the screen and cost nothing to draw");
  }
  ```

  `FrameStats::quads` and `sprites` still count every entity. Two unit tests (one
  reads the picture: the far quad is not in the middle). The pictures of `sprites`,
  `pictures` and `extras` are as they were.
- **A paused clock kept every message until the game went on.** A message is dropped
  when it is two frames old, but the sign to drop was given by the fixed step, and a
  clock stopped with `Time<Virtual>::pause()` takes none: a message written during a
  pause was handed to its reader when the game resumed, however much later (in
  `examples/lifecycle`, one written in frame 33 was read in frame 40). A frame in which
  the game's clock has not moved now gives the sign too, so a message lives two frames,
  paused or not. A message still waits for a fixed step that is slower than the frames,
  as in Bevy. The engine's own system for this replaces Bevy's two, so every game is a
  little smaller. Three unit tests, and the check "paused: a message is still dropped
  after two frames" in `examples/lifecycle`. Guide:
  [Pausing a game](docs/lifecycle/pause.md#pausing-a-game).
- **A jump asked for in a character's first frame was not made.** A `Character` only
  learns that it stands on something by walking, so a `MoveIntent` spawned with
  `jump: true` (or set in the frame the character appeared) was taken and forgotten.
  For that one frame the motor now stands the character first, without moving it, and
  then jumps. In the air nothing changes: it falls as one that asked for nothing. Unit
  test `a_jump_asked_for_in_the_first_frame_is_made`.
- **Removing `AnimationLayers` left bones in their last layered pose.** A layer that
  went out put back the bones it alone had moved; removing the whole component did
  not, and nothing wrote those bones again. The component's remove hook now puts them
  back as they stand in the file, and the player poses the rest from the next frame.
  Unit test `removing_the_layers_puts_back_the_bones_they_alone_moved`; `examples/layers`
  has a ninth copy that loses its component and a tenth check for it.
- **A switch from Blender set to "off" was on.** `SpawnPoint`, `ColliderMarker`,
  `Trigger` and `NoFog` were read by whether the property was there, so an unticked box
  or the text `off` still switched them on; `NoGrab`, `Ledge` and `NoAutoLod` took the
  number 0 for off but the texts `off`, `no` and `false` for on. Every switch is now
  read by one rule, in the converter (`lod.switch_on`) and in the engine
  (`Value::is_on`, and the new `Properties::on("Name")`): not there, not ticked, the
  number 0 and the words `off`, `no`, `false`, `0` (in any capitals) are off, anything
  else is on. `Character`, `MoveIntent`, `FaceMovement` and `AimTarget`, when a game
  registers them as properties, follow it too. **This changes a level** in which one
  of these is set to 0 or to one of those words: it was on, and is off now.

  ```rust
  if properties.on("Lit") { /* there, and not switched off */ }
  ```

  Guide: [Switches: on and off](docs/blender-properties.md#switches-on-and-off).
- **`ps2-gs`: `Snapshot::pixel` with an `x` past the width read from the next row.**
  It panics now, as it did for a row past the last. And **`Packet::len` was 0 for a
  packet that was not empty** (it counted register writes, so a packet of image data
  alone had no length): `len` is now the size in quadwords, 0 exactly when `is_empty`,
  and the count of register writes is the new `Packet::writes`. Four unit tests. No
  picture changed: the six reference checksums are as they were.
- **In the PC's window the mouse now turns the camera without end** (macOS and Windows).
  The window library cannot hold the pointer, so at the screen's edge the mouse used to
  stop turning the right stick. Now, while the game has the mouse (after a click, until
  Escape) and its window is in front, the cursor is put back at the window's centre
  whenever it is more than an eighth of the window from it, with the system's own call
  (CoreGraphics `CGWarpMouseCursorPosition` on macOS, `SetCursorPos` on Windows, through
  `extern "C"`, no new crate), and only the player's movement counts, never the jump
  (`desktop/recentre.rs`, six unit tests of the arithmetic). Linux is as before. Desktop
  code only: console and web builds, the tests' runs (no window, the mouse never taken)
  and the reference pictures are untouched (quads 0x3d83e41d on PC). Checked on this Mac:
  the tests, a 90-frame window run, and the system calls themselves (a warp to where the
  cursor already was succeeds); and a person tried it with a real mouse on a Mac
  (`./x pc cameras --run`) and reported that it works. Windows only type-checked, not run.
- Collision in a level wider than the lookup grid (64 cells a side: 256 m at 4 m cells, 512 m at 8 m): beyond the 64th cell the lookups took a place for outside the level, so a character there fell through the ground (found by FFNano with a 1536 m world: 38 of 53 checks failed). The cells now grow to cover the level. The converter warns about such a level, with the triangles in its fullest cell, and stops the build over 65 535 collision triangles instead of dropping the rest silently.
- **A layer that went out left its last pose on bones only it moved.** When a layer of
  an `AnimationLayers` came to weight 0 or was stopped, a masked bone that the
  animation under it does not move (the head, in a walk that only moves limbs) kept the
  layer's last pose: a few ten-thousandths after an eased fade, the whole pose after
  `hold(0.0)`, a fade of no seconds or `stop()`. Such bones are now put back to how
  they stand in the file in the frame the layer goes out, and likewise the bones of a
  mask that is replaced. A layer that stays out costs nothing more. Found by
  `examples/states`; `examples/layers` has a check for it. (Layers are new in this
  release: no released version had the fault.)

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
