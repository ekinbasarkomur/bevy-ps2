# `gleamway`

Category: [Examples](README.md) › Small complete games

## What it shows

**Gleamway**: a whole small game in two levels. A title menu, options kept as settings, a
save slot with an autosave, a character on a follow camera, glints to collect, a gate, a
level change behind a fade and a loading screen, a pause menu, sound and music.

## Picture

![The example gleamway on screen](../images/examples/gleamway.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gleamway --run` |
| In a browser | `./x web gleamway --run` |
| On a console | `./x ps2 gleamway --release --run` |
| Its checks | `./x pc gleamway --test`, `./x web gleamway --test`, `./x ps2 gleamway --release --test` |

## Controls

Left stick or d-pad: walk. Cross: jump. Right stick, or L1 and R1: swing the camera.
START: pause. In menus: d-pad to move, Cross to choose, Triangle or Circle to go back.
Without a controller it plays itself.

## What it checks

33 checks (`./x pc gleamway --test`); the program prints each with `ok` or `FAIL`:

- the screens came in the script's order
- the title menu's focus starts on NEW GAME and goes down to OPTIONS
- every choice was the item the focus was on
- the story is two pages in a text box
- five glints are counted, on the HUD and its bar too
- a ray stops at the shut gate
- the same ray goes through once it is open
- the gate has sunk, and the character has walked through it
- the view went over to the camera at the gate, and came back
- the camera is never behind a wall of the level
- ... though walls were in its way
- the HUD is inside the safe area, in its corners
- three levels came in behind a loading screen whose bar grew
- the pond takes the same video memory, meshes and scenes on the second visit
- back on the title, the levels' video memory and meshes have been given back
- every fade covered the whole screen
- the autosave was written, with its notice on screen first
- the notice stayed for a second and is gone
- the slot reads back with its summary and the progress
- CONTINUE leads to the pond with the five glints
- the settings were read, or were not there yet, before the game began
- the sliders set them
- each change was stored once it had settled, and reads back
- the sound output opened
- the title's music plays
- with its control at nothing the music is silent, and plays on
- the effects slider's note is in the effects group: it is heard
- the voice slider's note is in the voice group: silent at nothing, heard above
- the beacon is not heard beyond its range, and louder with every quarter nearer
- the stone holds a voice only in earshot
- four of the pond's five glints were taken on the way
- frames of play were timed (on a console: and the worst fits a PAL frame)
- the heap stays far inside the console's

## Uses

| Feature or property | Where in this example |
|---|---|
| [An action map](../features/action-map.md) | `Actions` at `src/lib.rs` line 381; `Action` at line 73; `Binding` at line 418 |
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/demo.rs` line 544 |
| [Animations from Blender](../features/animations.md) | `AnimationPlayer` at `src/world.rs` line 591; `.animation` at line 665 |
| [Assets by name](../features/assets.md) | the file `assets/gate.png` |
| [An autosave with its notice](../features/autosave.md) | `AutosavePlugin` at `src/lib.rs` line 314; `Autosave` at `src/demo.rs` line 339; `Autosaved` at line 343; `SaveNotice` at line 346 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 312; `small_app` at line 310 |
| [Blob shadows](../features/blob-shadows.md) | `BlobShadow` at `src/world.rs` line 324 |
| [Several cameras and glides between them](../features/camera-blends.md) | `CameraPriority` at `src/demo.rs` line 545; `CameraBlend` at `src/world.rs` line 361; `Ease` at line 425 |
| [Camera shake](../features/camera-shake.md) | `CameraShake` at `src/world.rs` line 359 |
| [The character controller](../features/character-controller.md) | `Character` at `src/world.rs` line 290; `.walk` at line 636 |
| [Colliders and layers](../features/colliders.md) | `Collider` at `src/world.rs` line 325; `Overlaps` at line 677; `OverlapStarted` at line 761 |
| [Behaviour from custom properties](../features/custom-properties.md) | `Properties` at `src/world.rs` line 395 |
| [Fades between screens](../features/fades.md) | `Fade` at `src/demo.rs` line 533; `FadeCovered` at `src/lib.rs` line 670 |
| [Fixed cameras and cameras on a rail](../features/fixed-and-rail-cameras.md) | `FixedCamera` at `src/world.rs` line 424 |
| [Fixed steps](../features/fixed-steps.md) | `Fixed` at `src/world.rs` line 347 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/demo.rs` line 544; `Swing` at `src/world.rs` line 347 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/demo.rs` line 533 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/demo.rs` line 197; `GamepadButton` at line 76 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/world.rs` line 241; `.push_out` at line 640 |
| [Switching and unloading levels](../features/levels.md) | `Levels` at `src/demo.rs` line 334 |
| [A loading screen](../features/loading-screens.md) | `Loading` at `src/demo.rs` line 319 |
| [Markers and templates](../features/markers-and-templates.md) | `.marker` at `src/demo.rs` line 605 |
| [Materials](../features/materials.md) | `.textured` at `src/world.rs` line 405 |
| [Menus](../features/menus.md) | `Menu` at `src/demo.rs` line 344; `MenuItem` at `src/lib.rs` line 499; `MenuChosen` at `src/demo.rs` line 342; `MenuChanged` at `src/lib.rs` line 612; `MenuBack` at line 614 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/world.rs` line 405; `Camera3d` at line 351 |
| [Characters moved by intent](../features/move-intent.md) | `Character` at `src/world.rs` line 290 |
| [Music from a file](../features/music.md) | `.crossfade_music` at `src/lib.rs` line 444 |
| [Panels, bars and icons](../features/panels-and-bars.md) | `NineSlice` at `src/demo.rs` line 350; `Bar` at line 352 |
| [Particles](../features/particles.md) | `Rng` at `src/world.rs` line 585 |
| [Pause](../features/pause.md) | `Paused` at `src/demo.rs` line 322; `.pause` at `src/lib.rs` line 826 |
| [Sounds placed in the world](../features/positional-sound.md) | `SoundEmitter` at `src/world.rs` line 442; `SoundListener` at line 323 |
| [Random numbers that repeat](../features/random-numbers.md) | `Rng` at `src/world.rs` line 585 |
| [Rays](../features/rays.md) | `.ray` at `src/demo.rs` line 436 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/demo.rs` line 61; `self_play` at line 206 |
| [Anchors and the TV's safe area](../features/safe-area.md) | `Anchor` at `src/lib.rs` line 435; `SafeArea` at `src/demo.rs` line 340 |
| [Save slots](../features/save-slots.md) | `Slot` at `src/demo.rs` line 515 |
| [Settings that are kept](../features/saved-settings.md) | `SettingsPlugin` at `src/lib.rs` line 319; `SettingsFile` at `src/demo.rs` line 338; `SaveData` at `src/lib.rs` line 135 |
| [Saves](../features/saves.md) | `SaveError` at `src/lib.rs` line 143; `SaveData` at line 135; `SaveWriter` at line 139; `SaveReader` at line 143 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/demo.rs` line 334; `SceneId` at `src/lib.rs` line 222 |
| [World to screen and screen to world](../features/screen-points.md) | `.world_to_screen` at `src/world.rs` line 704; `View` at line 678 |
| [A second controller](../features/second-controller.md) | `Port` at `src/demo.rs` line 217 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/demo.rs` line 738 |
| [Sound effects](../features/sound-effects.md) | `Audio` at `src/demo.rs` line 533; `Sound` at `src/lib.rs` line 406; `SoundId` at line 265; `Voice` at line 298 |
| [Spawn points](../features/spawn-points.md) | `.spawn_point` at `src/world.rs` line 300 |
| [Sprite sheets and animation](../features/sprite-animation.md) | `Repeat` at `src/world.rs` line 445 |
| [Sprites](../features/sprites.md) | `TextureId` at `src/lib.rs` line 254 |
| [Text](../features/text.md) | `Text` at `src/demo.rs` line 346; `TextStyle` at line 476; `Align` at `src/lib.rs` line 777; `VAlign` at line 778 |
| [A text box that types](../features/text-box.md) | `TextBox` at `src/demo.rs` line 345; `TextBoxFinished` at `src/lib.rs` line 796 |
| [Timers, delays and cooldowns](../features/timers.md) | `Delay` at `src/world.rs` line 427; `Cooldown` at line 321 |
| [Trigger zones](../features/triggers.md) | `OverlapStarted` at `src/world.rs` line 761 |
| [Tweens](../features/tweens.md) | `Tween` at `src/world.rs` line 443; `Ease` at line 425; `Repeat` at line 445 |
| [Volume groups, fades and crossfades](../features/volume-groups.md) | `Volumes` at `src/lib.rs` line 154; `Group` at line 632; `Playback` at line 645 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Walker.glb` |
| [`COL_<Name>` collections](../properties/COL.md) (property) | the file `assets/collision/COL_Hamlet.glb` |
| [`ColliderMarker`](../properties/ColliderMarker.md) (property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Hamlet.glb` |
| [`PROP_<Name>` collections](../properties/PROP.md) (property) | the file `assets/props/PROP_Flag.glb` |
| [`PropSpawn`](../properties/PropSpawn.md) (property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [`Rotate`](../properties/Rotate.md) (property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [`SpawnPoint`](../properties/SpawnPoint.md) (property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [Animation names: the names of NLA tracks](../properties/animation-names.md) (property) | `.animation` at `src/world.rs` line 665 |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](../properties/marker-names.md) (property) | `.marker` at `src/demo.rs` line 605 |
| [Your own properties](../properties/your-own.md) (property) | `Properties` at `src/world.rs` line 395 |
- **Engine types:** [`Action`](../reference.md#action),
  [`Actions`](../reference.md#actions), [`Align`](../reference.md#align),
  [`Anchor`](../reference.md#anchor),
  [`AnimationPlayer`](../reference.md#animationplayer), [`Audio`](../reference.md#audio),
  [`Autosave`](../reference.md#autosave),
  [`AutosavePlugin`](../reference.md#autosaveplugin),
  [`Autosaved`](../reference.md#autosaved), [`Bar`](../reference.md#bar),
  [`Binding`](../reference.md#binding), [`BlobShadow`](../reference.md#blobshadow),
  [`Camera3d`](../reference.md#camera3d), [`CameraBlend`](../reference.md#camerablend),
  [`CameraPriority`](../reference.md#camerapriority),
  [`CameraShake`](../reference.md#camerashake), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor), [`Collider`](../reference.md#collider),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Cooldown`](../reference.md#cooldown),
  [`Delay`](../reference.md#delay), [`Display`](../reference.md#display),
  [`Ease`](../reference.md#ease), [`Fade`](../reference.md#fade),
  [`FadeCovered`](../reference.md#fadecovered),
  [`FixedCamera`](../reference.md#fixedcamera),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Group`](../reference.md#group),
  [`Levels`](../reference.md#levels), [`Menu`](../reference.md#menu),
  [`MenuBack`](../reference.md#menuback), [`MenuChanged`](../reference.md#menuchanged),
  [`MenuChosen`](../reference.md#menuchosen), [`MenuItem`](../reference.md#menuitem),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`MeshId`](../reference.md#meshid), [`Meshes`](../reference.md#meshes),
  [`NineSlice`](../reference.md#nineslice),
  [`OverlapStarted`](../reference.md#overlapstarted),
  [`Overlaps`](../reference.md#overlaps), [`Playback`](../reference.md#playback),
  [`Port`](../reference.md#port), [`Properties`](../reference.md#properties),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`Repeat`](../reference.md#repeat), [`Rng`](../reference.md#rng),
  [`SafeArea`](../reference.md#safearea), [`SaveData`](../reference.md#savedata),
  [`SaveError`](../reference.md#saveerror), [`SaveNotice`](../reference.md#savenotice),
  [`SaveReader`](../reference.md#savereader), [`SaveWriter`](../reference.md#savewriter),
  [`Saves`](../reference.md#saves), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`SettingsFile`](../reference.md#settingsfile),
  [`SettingsPlugin`](../reference.md#settingsplugin), [`Slot`](../reference.md#slot),
  [`Sound`](../reference.md#sound), [`SoundEmitter`](../reference.md#soundemitter),
  [`SoundId`](../reference.md#soundid), [`SoundListener`](../reference.md#soundlistener),
  [`Swing`](../reference.md#swing), [`Text`](../reference.md#text),
  [`TextBox`](../reference.md#textbox),
  [`TextBoxFinished`](../reference.md#textboxfinished),
  [`TextStyle`](../reference.md#textstyle), [`TextureId`](../reference.md#textureid),
  [`Tween`](../reference.md#tween), [`UiPlugin`](../reference.md#uiplugin),
  [`VAlign`](../reference.md#valign), [`View`](../reference.md#view),
  [`Volumes`](../reference.md#volumes). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 15 files in `examples/gleamway/assets/`, made by `make-art.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/gleamway/src/lib.rs`, with `world.rs` (what happens in a level) and `demo.rs`
(the script that plays the game, and its checks); `assets/` holds two levels with their
collision, the character, three props, five pictures and two tunes.

## See also

- Guide: [A whole small game](../showcase.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
