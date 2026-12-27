# A whole small game: how its parts use the engine

`examples/gleamway` is a complete game of two small levels, made of the engine's parts
and nothing else: a title menu, options, a save, a character and a camera, things to
collect, a gate, a way on to a second level, a pause menu, sound and music. It was
written from this book alone, as a test of the book. This page is a tour of it by
feature: for each, the page that explains the feature, and the function in the game
that uses it.

It passes its 33 checks on a PC and on the web, and compiles for the console. It has
**not been run on a console yet**.

```sh
./x pc gleamway --release --run     # play it in a window
./x web gleamway --run              # play it in a browser
./x pc gleamway --test              # watch it play itself: 33 checks
```

| | Controller | Keyboard and mouse (web, and the PC's window) |
|---|---|---|
| Walk | left stick or d-pad | W A S D, or the arrow keys |
| Jump | ✕ | Space |
| Swing the camera | right stick, or L1 and R1 | the mouse, or Q and E |
| Pause | START | Enter |
| Menus | d-pad, ✕ to choose, △ or ○ to go back | arrows, Space, F or V |

The keys are the engine's fixed layout ([Input](input.md#keyboard-and-mouse)). In the
window and on the page the game is yours from the start; F1 (or **Play by itself**)
starts it again playing its script.

Find the glints in the hamlet. Four of the five open the gate in the wall; the plate
behind it leads on to the pond, where stepping stones cross to a humming beacon.

## The three files

| File | What is in it |
|---|---|
| `src/lib.rs` | The screens (one Bevy state, `Screen`), the menus, the settings, the save, the loading screen, the text box, the pause |
| `src/world.rs` | What happens in a level: the character, the camera, the glints, the gate, the ways on, the HUD |
| `src/demo.rs` | The script that plays the whole game when there is no controller, and the checks that watch it |

`make-art.py` writes the four textures, the panel and the two tunes in `assets/`. The
levels, the character and the props are those of `examples/scene` and
`examples/hopper`, copied.

## Screens

[Menus, HUDs and screens](ui.md) describes the pattern: one `States` enum, a system set
per screen with `run_if(in_state(..))`, and `DespawnOnExit` on everything a screen
spawns. `Screen` in `lib.rs` has seven values (`Title`, `Options`, `Loading`, `Talk`,
`Game`, `Paused`, `Ending`), and `main` is where they are wired.

Things that outlive one screen but not a visit to a level (the level's root, the
player, the camera, the HUD) carry a `Session` marker instead, and `open_title`
despawns them.

- **The title menu**: `open_title` and `title_menu`. `CONTINUE` is there only when
  `Saves::newest_slot` finds a save; its line shows the slot's summary.
- **Options**: `open_options` and `options_menu`. Three sliders, one per sound group,
  each `MenuItem::slider(..).step(2)`. A `MenuChanged` message sets a field of
  `Settings`; the system `volumes` hands them to `Audio::set_volumes` whenever they
  change. Each change also plays a short note in the slider's own group, so that the
  player hears what the slider does.
- **Pause**: `pause`, `open_paused`, `resume_clock`, `pause_menu`. Entering the state
  calls `Time<Virtual>::pause`, leaving it `unpause`. The menu, the fade and the
  autosave's notice run on real time and so keep going
  ([Time](time.md), [ui.md](ui.md#5-pause)).
- **A text box**: `open_talk` and `talk`: a `TextBox` on a `NineSlice` panel, and a
  `TextBoxFinished` message that leads on.

## Settings and the save

[Saves](saves.md).

- `Settings` implements `SaveData` (a tag, a version, three bytes) and is a resource
  kept by `SettingsPlugin::<Settings>::new("settings")`: read before `Startup`, stored
  again by itself once it has stopped changing. The game never calls store.
- `Progress` (the level, the glints found, the seconds played) is what a slot holds.
  `world::ways_on` asks for the autosave when the player steps on the plate:
  `autosave.request_slot(0, &summary, seconds, progress.to_bytes())`. The
  notice is a `Text` beside a `SaveNotice`, spawned once in `setup`, drawn above
  the fade and the loading screen (`Z_NOTICE`).
- `title_menu` reads it back for `CONTINUE` with `Saves::load_slot` and
  `Progress::from_bytes`.

## Levels and loading

[Levels and loading](levels.md).

- `curtain` waits for `FadeCovered`, then does what was asked for behind the covered
  screen: `Levels::switch_to(place.level, place.collision)` and the `Loading` state.
- `open_loading` and `loading`: a word and a `Bar` set from `Levels::progress`, drawn
  at `Z_LOADING`, which is above `Fade::Z`: the fade stays down while the level comes
  in, and the loading screen is drawn over it. When `Levels::scene` answers,
  `world::arrive` spawns the level under a root and `fade.uncover` shows it.
- `world::arrive` uses `Scenes::spawn_point` for where the player starts. The
  character and its camera stay from level to level, and `arrive` finds them by what
  they are: `Query<.., With<Player>>` and the one `FollowCamera`. No resource keeps
  their entities.
- The pond's glints and its beacon are the level's own objects with a `Pickup` and a
  `Goal` property. `main` makes both components of the game
  (`.property::<world::Pickup>("Pickup")`,
  [Your own properties as components](BLENDER.md#your-own-properties-as-components)),
  and `world::furnish` asks for them with two queries: each `Pickup` gets a trigger and
  a tween, and the `Goal` the beacon's trigger and its hum.
- Going back to the title calls `Levels::unload`. The checks compare the free video
  memory and the count of meshes of the second visit to the pond with the first.

## The character, and collision

[Collision and movement](collision.md).

- `world::walk`: the stick (through `Actions`, see [Input](input.md)) turned by the
  camera's `yaw`, then `Character::walk` on the level's `Collision`.
- **Things made in code in a level from a file.** The hamlet's wall, gate and humming
  stone are meshes built in `world.rs` (`Block`: a box *with* texture coordinates,
  which `Mesh::cuboid` does not have). Their collision is a second `Collision`,
  `works(gate_shut)`, handed to `Scenes::add_collision`. After `Character::walk` on
  the level, `walk` pushes the character out of it with `Collision::push_out`.
- **The gate**: `world::gate`. With four glints, `Scenes::set_collision` puts
  `works(false)` in the old collision's place, a `Tween::translate` sinks the mesh,
  and for a moment a `FixedCamera` with a higher `CameraPriority` and a `CameraBlend`
  shows it, with a `CameraShake`.
- **Triggers**: glints, the plate and the beacon are `Collider`s with `.as_trigger()`
  on a layer of their own. `world::pick_up` reads `OverlapStarted`;
  `world::ways_on` asks `Overlaps::touching`.

## The camera

[Cameras](camera.md). `world::arrive` spawns
`FollowCamera::new(player).at(distance, height).swing(Swing::Fixed).walls(scene)`:
it comes forward rather than look through a wall of the level. L1 and R1 (and the
right stick) turn its `yaw` in `world::walk`. A `SoundListener` sits on the same
entity.

## Tweens, delays, popups

[Time, tweens and random numbers](time.md). A glint turns with
`Tween::rotate(..).repeat(Repeat::Loop)`; taken, it gets a `Tween::scale` down to
nothing and a `Delay`, and `world::tidy` despawns what its delay has run out on. The
`+1` is a `Text` placed with `View::world_to_screen` and moved by a
`Tween::translate`.

## The HUD

`world::open_hud` and `world::hud`: a `NineSlice` panel, a count and a `Bar` in the
top left corner, the level's name in the top right, all placed with `Anchor`, which
keeps them inside the `SafeArea`. The checks measure that.

## Sound and music

[Sound and music](audio.md).

- Effects are made in code in `setup` (`Sound::tone` and friends) and played with
  `Audio::play_with(sound, Playback { group: Group::Effects, .. })`.
- The humming stone in the hamlet and the beacon of the pond carry
  `SoundEmitter::looped(hum, HUM_RANGE)`: louder the nearer the camera's
  `SoundListener` comes, and no voice at all out of earshot.
- `play_tune` calls `Audio::crossfade_music` when the level's tune is not the one
  playing.

## The script and the checks

[Testing a game](testing.md). `demo::attract` waits 50 frames on the title for a
controller. If there is one, the game is the player's. If there is none (which is
always so in `--test` on a PC and on the web), or the player asked for it with F1 or
**Play by itself** (`bevy_ps2::self_play_asked()`: in the window and on the page the
keyboard is always plugged in), it plays `demo::script()`, a `Recording`
of about 1500 frames, with `Controllers::play`: through the options, a new game, the
story, five glints, the gate, the plate, the pond, the pause menu, the options again,
the stones, the beacon, the title, `CONTINUE`, and back.

`demo::watch` notes what it sees each frame, and `demo::checks` judges it in the
script's last frame. Among the 33: a ray stops at the shut gate and passes the open
one; the segment from the character to the camera never crosses a wall of the level;
the slot reads back with its summary; every stored setting reads back; a slider's
note is heard or not as its group's volume says; the beacon's level rises quarter by
quarter of its range; every fade had a covered frame.

Two things about the script are worth copying, and one is not:

- The clock: `main` sets `TimeUpdateStrategy::ManualDuration` to one TV frame, as
  `examples/tiles` does, so that a frame of the script moves the game by the same
  amount everywhere. `demo::attract` takes it away again when a controller is found.
- The script walks by dead reckoning (`Script::walk_to`), which works because walking
  is relative to the camera's `yaw` and the camera never swings by itself
  (`Swing::Fixed`).
- On a console the script only runs with **no controller in port 1**. A game of your
  own would rather choose by a build feature.

The frame's work (`FrameStats::work_micros`) is printed per phase: menus, loading,
text box, hamlet, pond. On a PC and on the web it measures the software model of the
graphics chip and is printed to be looked at; only on a console is the worst frame of
play checked against the 20 ms of a PAL frame ([Performance](performance.md)).

## What it does by hand, and why

The engine can do four things here by components that this game does itself. They
were left so on purpose when the other examples were moved
([ECS and state machines](ecs-and-state-machines.md#what-was-left-alone-and-why)):

| By hand | The component way | Why it stays |
|---|---|---|
| `world::walk` calls `Character::walk` | `MoveIntent` | After the walk on the level, the character is pushed out of a second collision of the game's own (the wall and the gate). The `MoveIntent` job walks on one collision |
| `world::walk` reads `Actions` | `PlayerInput` and `ActionState` | One more job every frame, in the one game whose worst frame is to be checked on a console |
| `world::walk` chooses "Walk" or "Idle" | `AnimateByState` | The table is read after the animation job of the frame: the change would show a frame later than it does, and this game's recorded run is kept the same to the frame |
| `leave`, `curtain`, `loading`: a fade, `Levels::switch_to`, a loading bar | `LevelExit`, `LevelFade`, `LevelLoaded` | Three ways lead from screen to screen here (a plate, a menu, the end) and a door is one of them. Tried: a `LevelLoaded` reader and a second Bevy state for the curtain gave the same run and cost 195 KiB more of the program and 137 KB more of heap on a PC |

## What is not in it yet

Marked in `world.rs` with `PARTICLES (not merged yet)` and `FOG (not merged yet)`:
sparks where a glint is taken, dust at the gate's foot, and fog over the pond. No
Blender file was made for this game: the trigger volumes are colliders made in code,
and what comes from Blender (spawn points, a marker, objects with a property, the
level's collision) is what the reused levels already had.
