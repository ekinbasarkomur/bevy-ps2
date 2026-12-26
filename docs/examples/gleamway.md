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

- **Features:** [An action map](../features/action-map.md), [An autosave with its notice](../features/autosave.md), [Bevy's App and ECS on the console](../features/bevy-app.md), [Several cameras and glides between them](../features/camera-blends.md), [Camera shake](../features/camera-shake.md), [Fades between screens](../features/fades.md), [Fixed cameras and cameras on a rail](../features/fixed-and-rail-cameras.md), [Switching and unloading levels](../features/levels.md), [A loading screen](../features/loading-screens.md), [Markers and templates](../features/markers-and-templates.md), [Menus](../features/menus.md), [Panels, bars and icons](../features/panels-and-bars.md), [Pause](../features/pause.md), [Sounds placed in the world](../features/positional-sound.md), [Random numbers that repeat](../features/random-numbers.md), [Recorded input and games that play by themselves](../features/recorded-input.md), [Anchors and the TV's safe area](../features/safe-area.md), [Save slots](../features/save-slots.md), [Settings that are kept](../features/saved-settings.md), [Spawn points](../features/spawn-points.md), [A text box that types](../features/text-box.md), [Timers, delays and cooldowns](../features/timers.md), [Tweens](../features/tweens.md), [Volume groups, fades and crossfades](../features/volume-groups.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [`COL_<Name>` collections](../properties/COL.md), [`ColliderMarker`](../properties/ColliderMarker.md), [`LVL_<Name>` collections](../properties/LVL.md), [`PROP_<Name>` collections](../properties/PROP.md), [`PropSpawn`](../properties/PropSpawn.md), [`Rotate`](../properties/Rotate.md), [`SpawnPoint`](../properties/SpawnPoint.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Marker names: `<name>`, `<name>.001`, `<name>.002`](../properties/marker-names.md), [Your own properties](../properties/your-own.md)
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
