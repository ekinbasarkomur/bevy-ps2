# A whole small game: how its parts use the engine

`examples/gleamway` is a complete game of two small levels, made of the engine's parts
and nothing else: a title menu, options, a save, a character and a camera, things to
collect, a gate, a way on to a second level, a pause menu, sound and music. It was
written from this book alone, as a test of the book. This page is a short tour of it by
feature: for each, the chapter that explains the feature, and the function in the game
that uses it. The long tour, which reads the code in order with every check explained,
is the game's own page: [`gleamway`](examples/gleamway.md).

It passes its 33 checks on a PC and on the web. On a console 32 of them passed on 27 December
2026: one frame of the hamlet took 24 ms, and a PAL frame has 20. It has changed since and has
**not been run there again**. Its program takes 3,230 KiB of the 4,096 KiB a console program
may take.

![The hamlet seen from behind the character: the hut, the windmill, a stone wall across the back with a wooden gate, a count and a bar in the top left corner, THE HAMLET in the top right](images/examples/gleamway-hamlet.png)
*The first level, the hamlet: the level is a file, the wall, the gate and the golden
glints were put there by the game's code, and the panel in the corner is the HUD.*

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
window and on the page the game is yours from the start; F1 (or **Play by itself**
under the picture on the page) starts it again playing its script.

Find the glints in the hamlet. Four of the five open the gate in the wall; the plate
behind it leads on to the pond, where stepping stones cross to a humming beacon.

## The three files

| File | What is in it |
|---|---|
| `src/lib.rs` | The screens (one Bevy state, `Screen`), the menus, the settings, the save, the loading screen, the text box, the pause |
| `src/world.rs` | What happens in a level: the character, the camera, the glints, the gate, the ways on, the HUD |
| `src/demo.rs` | The script that plays the whole game when nobody holds the controller, and the checks that watch it |

`make-art.py` writes the four textures, the panel and the two tunes in `assets/`. The
levels, the character and the props are those of `examples/scene` and
`examples/hopper`, copied.

## Screens

A *state* is Bevy's word for "which screen the game is on": one value of an enum, with
systems that run when it is entered, left, or while it lasts
([Bevy in brief](bevy-in-brief.md)). [Menus, HUDs and screens](ui.md) describes the
pattern: one `States` enum, systems per screen with `run_if(in_state(..))`, and
`DespawnOnExit` on everything a screen spawns. `Screen` in `lib.rs` has seven values
(`Title`, `Options`, `Loading`, `Talk`, `Game`, `Paused`, `Ending`), and `main` is
where they are wired:

From `examples/gleamway/src/lib.rs`, lines 337-366:

```rust
        .init_state::<Screen>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Screen::Title), open_title)
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Loading), open_loading)
        // ...
                loading.run_if(in_state(Screen::Loading)),
                // The game itself stands still on every other screen.
                (
                    world::walk,
                    world::pick_up,
                    world::gate,
                    world::ways_on,
                    pause,
                )
                    .run_if(in_state(Screen::Game)),
```

Each `OnEnter` system builds a screen; the systems of play run only while the state is
`Game`, which is all that "pause" needs.

Things that outlive one screen but not a visit to a level (the level's root, the
player, the camera, the HUD) carry a `Session` marker instead, and `open_title`
despawns them.

- **The title menu**: `open_title` and `title_menu`
  ([Menus](ui.md#menus)). The line at the bottom of the screen is read from the save
  slot with `Saves::slot(0)`: its summary, `NO SAVE YET` or `THE SAVE IS DAMAGED`.
  `CONTINUE` is always in the menu; chosen without a save that reads back, it plays a
  "no" sound and nothing else happens.
- **Options**: `open_options` and `options_menu`
  ([Toggles and sliders](ui.md#toggles-and-sliders)). Three sliders, one per sound group,
  each `MenuItem::slider(..).step(2)`. A `MenuChanged` message sets a field of
  `Settings`; the system `volumes` hands them to `Audio::set_volumes` whenever they
  change. Each change also plays a short note in the slider's own group, so that the
  player hears what the slider does.
- **Pause**: `pause`, `open_paused`, `resume_clock`, `pause_menu`. Entering the state
  calls `Time<Virtual>::pause`, leaving it `unpause`. The menu, the fade and the
  autosave's notice run on real time and so keep going
  ([Pause](ui/screens.md#pause), [Time](time.md)).
- **A text box**: `open_talk` and `talk`: a `TextBox` on a `NineSlice` panel, and a
  `TextBoxFinished` message that leads on
  ([A text box that types](ui/screens.md#a-text-box-that-types)).

## Settings and the save

[Saves](saves.md) is the chapter. A *save* is what the game stores on the memory card
(on a PC a folder, in a browser the browser's own storage) to go on later.

- `Settings` implements `SaveData` (a tag, a version, three bytes) and is a resource
  kept by `SettingsPlugin::<Settings>::new("settings")`: read before `Startup`, stored
  again by itself once it has stopped changing. The game never calls store.
- `Progress` (the level, the glints found, the seconds played) is what a slot holds.
  Stepping on the plate only notes that a save is due; `world::arrive` asks for it
  once the player stands in the next level (the code is below). The notice is a `Text`
  beside a `SaveNotice`, spawned once in `setup`,
  drawn above the fade and the loading screen (`Z_NOTICE`).
- `title_menu` reads it back for `CONTINUE` with `Saves::load_slot` and
  `Progress::from_bytes`.

The request for the autosave, in `world::arrive`:

From `examples/gleamway/src/world.rs`, lines 393-399:

```rust
// Only asked for here: the notice comes on, and two frames later it is written.
autosave.request_slot(
    0,
    &progress.summary(),
    run.seconds as u32,
    progress.to_bytes(),
);
```

The four values are the slot's number, the line the title screen will show, a stamp
(here the seconds played) and the bytes to keep. The game only asks; the engine's
`AutosavePlugin` shows the notice and writes two frames later.

## Levels and loading

[Levels and loading](levels.md) is the chapter;
[Switching and unloading levels](levels.md#switching-and-unloading-levels) and
[A loading screen](levels.md#a-loading-screen) are the parts used here.

- `curtain` waits for `FadeCovered` (the message a [fade](ui/screens.md#fades-between-screens)
  sends when the screen is fully covered), then does what was asked for behind the
  covered screen: `levels.switch_to(PLACES[level].name)`, which takes the level's name
  and loads it with its collision, and the `Loading` state.
- `open_loading` and `loading`: a word and a `Bar` set from `Levels::progress`, drawn
  at `Z_LOADING`, which is above `Fade::Z`: the fade stays down while the level comes
  in, and the loading screen is drawn over it. When `Levels::scene` answers,
  `Levels` has spawned the level under a root entity of its own; `world::arrive` puts
  the player and the camera in it and `fade.uncover` shows it.
- `world::arrive` uses `Scenes::spawn_point` for where the player starts, and
  `world::furnish` uses `Scenes::marker(scene, "Goal")` for the beacon of the pond.
  The pond's glints are the level's own objects (props placed with `PropSpawn`) that
  carry a `Pickup` property of the level's own
  ([your own properties](blender-properties.md#behaviour-from-custom-properties)):
  `furnish` gives each a collider and a tween that bobs it.
- Going back to the title calls `Levels::unload`. The checks compare the free video
  memory and the count of meshes of the second visit to the pond with the first.

## The character, and collision

[A character that walks and jumps](characters.md) and [Collision](collision.md) are the
chapters. *Collision* is the unseen shape of the level that stops the character.

- `world::walk`: the stick (through `Actions`, see
  [An action map](input/more.md#an-action-map)) turned by the camera's `yaw`, then
  `Character::walk` on the level's `Collision`.
- **Things made in code in a level from a file.** The hamlet's wall, gate and humming
  stone are meshes built in `world.rs` (`Block`: a box *with* texture coordinates,
  which `Mesh::cuboid` does not have). Their collision is a second `Collision`,
  `works(gate_shut)`, handed to `Scenes::add_collision`. After `Character::walk` on
  the level, `walk` pushes the character out of it with `Collision::push_out`.
- **The gate**: `world::gate`. With four glints, `Scenes::set_collision` puts
  `works(false)` in the old collision's place, a `Tween::translate` sinks the mesh,
  and for a moment a `FixedCamera` with a higher `CameraPriority` and a `CameraBlend`
  shows it, with a `CameraShake`
  ([Several cameras and glides between them](camera/more-cameras.md#several-cameras-and-glides-between-them)).

  ![The gate half sunk into the ground, seen from a camera standing to one side of it](images/examples/gleamway-gate.png)
  *The fourth glint is taken: the gate sinks, seen by the second camera.*
- **Things that are touched**: glints, the plate and the beacon are `Collider`s on a
  layer of their own; the plate and the beacon are made with `.as_trigger()`
  ([Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)).
  `world::pick_up` asks `Overlaps::touching` what the player touches now;
  `world::ways_on` reads the `OverlapStarted` messages, so that a plate is stepped on
  once ([Hearing when a touch begins and ends](collision/colliders-and-triggers.md#hearing-when-a-touch-begins-and-ends)).

## The camera

[Cameras](camera.md#a-camera-that-follows). `world::arrive` makes the camera's
behaviour in four calls:

From `examples/gleamway/src/world.rs`, lines 365-368:

```rust
let follow = FollowCamera::new(player)
    .at(CAMERA_DISTANCE, CAMERA_HEIGHT)
    .swing(Swing::Fixed)
    .walls(level);
```

It follows the player from a set distance and height, never swings round by itself, and
comes forward rather than look through a wall of the level. L1 and R1 (and the right
stick) turn its `yaw` in `world::walk`. The `SoundListener`, the ears of the game, is
not on the camera but on the player.

## Tweens, delays, popups

[Time, tweens and random numbers](time.md). A *tween* moves a value smoothly from one
number to another over a set time. A glint turns with
`Tween::rotate(..).repeat(Repeat::Loop)`; taken, it gets a `Tween::scale` that grows it
a little and then shrinks it to almost nothing, and `world::tidy` despawns it when that
tween has finished. The `+1` is a `Text` placed with `View::world_to_screen`
([World to screen](camera/more-cameras.md#world-to-screen-and-screen-to-world)), moved
by a `Tween::translate`, and despawned when its `Delay` has run out.

## The HUD

A *HUD* is what is drawn over the game all the time: a score, a bar.
`world::open_hud` and `world::hud`: a `NineSlice` panel, a count and a `Bar` in the
top left corner, the level's name in the top right, all placed with `Anchor`, which
keeps them inside the `SafeArea`, the part of the picture every television shows
([Panels, bars and icons](ui/hud.md#panels-bars-and-icons),
[Anchors and the TV's safe area](ui/hud.md#anchors-and-the-tvs-safe-area)). The checks
measure that.

## Sound and music

[Sound and music](audio.md).

- Effects are made in code in `setup` (`Sound::tone` and friends,
  [Sounds made in code](audio.md#sounds-made-in-code)) and played with `Audio::play`,
  or with `Audio::play_with(sound, Playback { group: Group::Effects, .. })` where the
  volume group matters
  ([Volume controls](audio/volumes-and-places.md#volume-controls-master-music-effects-voice)).
- The humming stone in the hamlet and the beacon of the pond carry
  `SoundEmitter::looped(hum, HUM_RANGE)`: louder the nearer the player's
  `SoundListener` comes, and no voice at all out of earshot
  ([Sounds placed in the world](audio/volumes-and-places.md#sounds-placed-in-the-world)).
- `play_tune` calls `Audio::crossfade_music` when the level's tune is not the one
  playing ([Crossfading music](audio/volumes-and-places.md#crossfading-music)).

## The script and the checks

[Testing a game](testing.md) and
[Games that play by themselves](input/more.md#games-that-play-by-themselves).
`demo::attract` decides on the title screen who holds the controller. In a PC's window
and on a web page the game is the player's from the first frame, because the keyboard
counts as a controller that is always plugged in. Elsewhere it waits 50 frames for a
controller: if there is one, the game is the player's; if there is none (which is always
so in `--test` on a PC and on the web), it plays itself. It also plays itself when the
player asks for it with F1 or **Play by itself** (`bevy_ps2::self_play_asked()`). Then
it plays `demo::script()`, a `Recording`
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

![The pond: the character on a stepping stone over blue water, more stones ahead](images/examples/gleamway-pond.png)
*The pond, the second level, where the script ends its walk.*

## What it does by hand, and why

The engine can do four things here by components that this game does itself. They
were left so on purpose when the other examples were moved
([ECS and state machines](ecs/before-and-after.md#what-was-left-alone-and-why)):

| By hand | The component way | Why it stays |
|---|---|---|
| `world::walk` calls `Character::walk` | `MoveIntent` | After the walk on the level, the character is pushed out of a second collision of the game's own (the wall and the gate). The `MoveIntent` job walks on one collision. (The push could be a system of its own after the job, `.after(Ps2Systems::Jobs)`: [Order against the engine](lifecycle/engine.md). Here the walk is one function to read) |
| `world::walk` reads `Actions` | `PlayerInput` and `ActionState` | One more job every frame, in the one game whose worst frame is to be checked on a console |
| `world::walk` chooses "Walk" or "Idle" | `AnimateByState` | The table is read after the animation job of the frame: the change would show a frame later than it does, and this game's recorded run is kept the same to the frame |
| `leave`, `curtain`, `loading`: a fade, `Levels::switch_to`, a loading bar | `LevelExit`, `LevelFade`, `LevelLoaded` | Three ways lead from screen to screen here (a plate, a menu, the end) and a door is one of them. Tried: a `LevelLoaded` reader and a second Bevy state for the curtain gave the same run and cost 195 KiB more of the program and 137 KB more of heap on a PC |

## What is not in it yet

Marked in `world.rs` with `PARTICLES (not merged yet)` and `FOG (not merged yet)`:
sparks where a glint is taken, dust at the gate's foot, and fog over the pond. The
comments are older than the features: the engine has both now
([Particles](particles.md), [Fog by distance](effects/fog.md)), and the game does not
use them yet. No Blender file was made for this game: the trigger volumes are colliders
made in code, and what comes from Blender (spawn points, a marker, objects with a property, the
level's collision) is what the reused levels already had.

## Related chapters

- [`gleamway`](examples/gleamway.md): the game's own page, with the full tour of its
  source and what each of the 33 checks proves.
- [Your first game](first-game.md): a much smaller game made step by step.
- [Examples](examples/README.md): every example, with the chapter that walks through it.
