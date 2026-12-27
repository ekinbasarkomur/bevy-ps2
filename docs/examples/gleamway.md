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
| [Sprites](../2d.md#sprites) | `TextureId` at `src/lib.rs` line 254 |
| [Text](../2d/text.md) | `Text` at `src/demo.rs` line 346; `TextStyle` at line 476; `Align` at `src/lib.rs` line 777; `VAlign` at line 778 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/demo.rs` line 334; `SceneId` at `src/lib.rs` line 222 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Hamlet.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Hamlet.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Flag.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](../blender/names.md#marker-names-name-name001-name002) | `.marker` at `src/demo.rs` line 605 |
| [Aim assist](../aim.md#aim-assist-1) | `FollowCamera` at `src/demo.rs` line 544 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/world.rs` line 591; `.animation` at line 665 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/world.rs` line 665 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/gate.png` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/demo.rs` line 533; `Sound` at `src/lib.rs` line 406; `SoundId` at line 265; `Voice` at line 298 |
| [Music from a file](../audio/music.md#music-from-a-file) | `.crossfade_music` at `src/lib.rs` line 444 |
| [Volume groups, fades and crossfades](../audio/volumes-and-places.md#volume-groups-fades-and-crossfades) | `Volumes` at `src/lib.rs` line 154; `Group` at line 632; `Playback` at line 645 |
| [Sounds placed in the world](../audio/volumes-and-places.md#sounds-placed-in-the-world) | `SoundEmitter` at `src/world.rs` line 442; `SoundListener` at line 323 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 312; `small_app` at line 310 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/world.rs` line 395 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [Your own properties](../blender-properties.md#your-own-properties) | `Properties` at `src/world.rs` line 395 |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/demo.rs` line 544; `Swing` at `src/world.rs` line 347 |
| [Fixed cameras and cameras on a rail](../camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail) | `FixedCamera` at `src/world.rs` line 424 |
| [Camera shake](../camera/more-cameras.md#camera-shake) | `CameraShake` at `src/world.rs` line 359 |
| [Several cameras and glides between them](../camera/more-cameras.md#several-cameras-and-glides-between-them) | `CameraPriority` at `src/demo.rs` line 545; `CameraBlend` at `src/world.rs` line 361; `Ease` at line 425 |
| [World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/world.rs` line 704; `View` at line 678 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/world.rs` line 290; `.walk` at line 636 |
| [Characters moved by intent](../characters/intent.md#characters-moved-by-intent) | `Character` at `src/world.rs` line 290 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/world.rs` line 241; `.push_out` at line 640 |
| [Rays](../collision.md#rays) | `.ray` at `src/demo.rs` line 436 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/world.rs` line 325; `Overlaps` at line 677; `OverlapStarted` at line 761 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `OverlapStarted` at `src/world.rs` line 761 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [Frame counters](../debugging.md#frame-counters) | `FrameStats` at `src/demo.rs` line 533 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/demo.rs` line 197; `GamepadButton` at line 76 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/demo.rs` line 217 |
| [An action map](../input/more.md#an-action-map) | `Actions` at `src/lib.rs` line 381; `Action` at line 73; `Binding` at line 418 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/demo.rs` line 61; `self_play` at line 206 |
| [Switching and unloading levels](../levels.md#switching-and-unloading-levels) | `Levels` at `src/demo.rs` line 334 |
| [A loading screen](../levels.md#a-loading-screen) | `Loading` at `src/demo.rs` line 319 |
| [Spawn points](../levels/placing.md#spawn-points) | `.spawn_point` at `src/world.rs` line 300 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [Markers and templates](../levels/placing.md#markers-and-templates) | `.marker` at `src/demo.rs` line 605 |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [Blob shadows](../lighting/shadows-and-sky.md#blob-shadows) | `BlobShadow` at `src/world.rs` line 324 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/world.rs` line 405; `Camera3d` at line 351 |
| [Materials](../models/materials.md) | `.textured` at `src/world.rs` line 405 |
| [Saves](../saves.md#saves-1) | `SaveError` at `src/lib.rs` line 143; `SaveData` at line 135; `SaveWriter` at line 139; `SaveReader` at line 143 |
| [Save slots](../saves.md#save-slots) | `Slot` at `src/demo.rs` line 515 |
| [Settings that are kept](../saves.md#settings-that-are-kept) | `SettingsPlugin` at `src/lib.rs` line 319; `SettingsFile` at `src/demo.rs` line 338; `SaveData` at `src/lib.rs` line 135 |
| [An autosave with its notice](../saves.md#an-autosave-with-its-notice) | `AutosavePlugin` at `src/lib.rs` line 314; `Autosave` at `src/demo.rs` line 339; `Autosaved` at line 343; `SaveNotice` at line 346 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/demo.rs` line 738 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Delay` at `src/world.rs` line 427; `Cooldown` at line 321 |
| [Fixed steps](../time.md#fixed-steps) | `Fixed` at `src/world.rs` line 347 |
| [Tweens](../time.md#tweens) | `Tween` at `src/world.rs` line 443; `Ease` at line 425; `Repeat` at line 445 |
| [Random numbers that repeat](../time.md#random-numbers-that-repeat) | `Rng` at `src/world.rs` line 585 |
| [Menus](../ui.md#menus) | `Menu` at `src/demo.rs` line 344; `MenuItem` at `src/lib.rs` line 499; `MenuChosen` at `src/demo.rs` line 342; `MenuChanged` at `src/lib.rs` line 612; `MenuBack` at line 614 |
| [Panels, bars and icons](../ui/hud.md#panels-bars-and-icons) | `NineSlice` at `src/demo.rs` line 350; `Bar` at line 352 |
| [Anchors and the TV's safe area](../ui/hud.md#anchors-and-the-tvs-safe-area) | `Anchor` at `src/lib.rs` line 435; `SafeArea` at `src/demo.rs` line 340 |
| [Fades between screens](../ui/screens.md#fades-between-screens) | `Fade` at `src/demo.rs` line 533; `FadeCovered` at `src/lib.rs` line 670 |
| [Pause](../ui/screens.md#pause) | `Paused` at `src/demo.rs` line 322; `.pause` at `src/lib.rs` line 826 |
| [A text box that types](../ui/screens.md#a-text-box-that-types) | `TextBox` at `src/demo.rs` line 345; `TextBoxFinished` at `src/lib.rs` line 796 |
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
