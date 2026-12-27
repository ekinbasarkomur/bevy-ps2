# What still has to be tried on a real PlayStation 2

Start here and work from top to bottom. Part 1 is how to start a program. Part 2 is for a
person with a TV and a controller. Part 3 is what we run ourselves through the network,
because its result is text. Part 4 is measuring, when there is time.

**Where things stand (27 December 2026).** Almost every example has run on a PAL console
over the network and passed its checks. Nobody has watched, listened or played: the checks
cannot hear a crackle or see a picture shake. After that sweep three things changed for
**every** game (the wait for the TV, the start of the sound, places in 2D), and the changed
programs have not all run again.

The other files here have the details, one file a feature. When a line is done, tick it,
delete it from its file, and write what was seen into the docs. Delete a file when nothing
is left in it, and this folder when no file is left (`git grep console-todo` finds the
pages that name one).

## 1. How to start

You need:

- a PlayStation 2 with a network adapter, showing **ps2link**'s screen with its address;
- a computer on the same network with **Docker** (to build) and **ps2client** (to send).
  Set-up: [Getting started](../docs/getting-started.md#first-run-a-playstation-2);
- a TV with **sound, two speakers**; best a tube TV as well as a flat one;
- a DualShock 2; for three lines a second controller;
- a memory card in slot 1, formatted, with 50 KB free and nothing on it that you need;
- for the disc and the stick: a USB stick and a loader such as OPL.

Once, in the checkout, in `bash`:

```sh
docker build -t ps2dev-local docker/     # the toolchain; only if you do not have it yet
export PS2HOSTNAME=192.168.1.50          # your console's address, as ps2link shows it
```

Then paste this. `play tiles` builds `tiles`, sends it, and keeps handing it its files until
you press Ctrl-C:

```sh
play() {
    ./x ps2 "$1" --release || return
    ps2client -h "$PS2HOSTNAME" reset; sleep 1
    until ps2client -h "$PS2HOSTNAME" -t 1 ping > /dev/null 2>&1; do sleep 1; done
    (cd target/ps2/release && ps2client -h "$PS2HOSTNAME" execee "host:$1.elf")
}
```

- Why not `./x ps2 <name> --release --run`? That works too, but it stops handing out files
  after five quiet seconds or when the checks are done. Music, levels and streamed worlds
  need files later than that. (`play` is made of the same commands as `tools/ps2-test`; it
  has not been tried on a console yet. If it does not work, use `--run`.)
- **Most programs play by themselves first**, for 2 to 18 seconds. Then the controller is
  yours. `gleamway` is yours at once if a controller is in port 1.
- To let a program only check itself: `./x ps2 <name> --release --test`. It ends with PASS
  or FAIL. This needs `flock`, which a Mac does not have: use a Linux machine. If ps2client
  is on another machine than the build, copy `target/ps2/release/` there and run
  `tools/ps2-test target/ps2/release/<name>.elf self-play`, or the last line of `play`.
- Build one program, then play it. The folder holds the files of the game built **last**.
- Nothing happens? Press the console's reset button, start ps2link again, and see
  [Troubleshooting](../docs/troubleshooting.md).

## 2. With your eyes, ears and hands

The most important first. The minutes are guesses and leave out the building. If
you have one hour, do the first table.

### What every game has

| Done | Start | Do | Right | Wrong | Details | Min. |
|:-:|---|---|---|---|---|--:|
| ☐ | `play reactions` | Wait 5 s, then press □ and ✕ again and again. This one runs at **60 Hz** | The TV shows a steady picture. You hear thuds, a ringing blade, steps, a chime | Silence; crackle; no picture, or one that rolls | [reactions](reactions.md) | 5 |
| ☐ | `play beep` | Listen for 3 s, then ✕ ○ □ △, d-pad, left stick | One clean tone, then notes | Clicks, gaps, a rough tone | [audio2](audio2.md) | 3 |
| ☐ | `play echoes` | Listen to the 7 s script, then use the d-pad, ✕, □ | The buzz starts **right** and goes round, where the square is on the TV; tunes change without a gap; one short blip when stereo starts | Left and right swapped; wrong speed after the blip; one speaker dead | [audio2](audio2.md) | 8 |
| ☐ | `play jukebox`, then `play music` | Let each play for a minute; press the buttons | The tune is even, effects play over it | Stutter, clicks, a slow or fast tune | [audio2](audio2.md) | 6 |
| ☐ | `play quads` | Steer the square; **let go**; pull the controller out and put it back | It moves at once, without pressing ANALOG. It stands still when you let go. The picture does not shake or tear | It creeps by itself; it stays dead after plugging in; tearing | [input2](input2.md) | 4 |
| ☐ | `play cameras` | Watch 11 s; then hands off in each camera (△), then the right stick, ✕ | With hands off nothing turns. The camera stays out of the wall. The word HERO stays over the head | The view drifts by itself; jumps; a shake like noise | [camera](camera.md) | 6 |
| ☐ | `play tiles` | Watch 6 s, then walk far left and right, jump (✕), fall in the pit | Smooth scrolling. The boxes and the title stand still. Mirrored chicks are clean | Lines between tiles; text that shakes by a pixel; a stray column at a chick's edge | [2d](2d.md) | 6 |
| ☐ | `play rally` | Drive three laps (✕ gas, □ brake) | Always smooth, sound follows, the car goes straight with hands off the stick | Stutter; the car pulls to one side | [program-size](program-size.md) | 6 |
| ☐ | `play screens` | Watch 13 s, then use the menus, PLAY, ✕ for the text box, START | Panel, score and coin are wholly inside the picture **on a tube TV**. Smooth fades. The menu repeats at a good pace | Something cut off by the TV's edge; gaps in the panel's border; a flash before a fade | [ui](ui.md) | 6 |
| ☐ | `play display` | Watch; set the TV to 16:9 when the shapes get narrow | Square and disc look square and round; the bar slides evenly | An egg; a bar that jerks | [display](display.md) | 3 |

### From a disc image and a USB stick

Everything so far came through the network. A real game does not.

| Done | Start | Do | Right | Wrong | Details | Min. |
|:-:|---|---|---|---|---|--:|
| ☐ | `./x ps2 gleamway --release --iso`, then start `target/ps2/release/gleamway.iso` with OPL ([Disc images](../docs/disc-images.md)) | Play it to the end; save; start it again and choose CONTINUE | It starts, music plays through loading, the save is there | Black screen; no sound; stutter while loading; the save is gone | [showcase](showcase.md) | 15 |
| ☐ | The same with `levels` | Take the time a level needs, with a watch | The bar moves; no frozen picture | It stops for good; long freezes | [levels](levels.md) | 5 |
| ☐ | The same with `fields` | Let it run, then run on with the left stick | The world comes in without a stop | The picture stops when a tile comes in | [tiles](tiles.md) | 5 |
| ☐ | A USB stick: `./x ps2 rally --release`, copy to its top folder `target/ps2/release/rally.elf`, `target/ps2/release/audsrv.irx` and all of `target/assets/rally/`; start it with a launcher such as wLaunchELF | Drive a lap | As over the network, with sound. This way has never been tried | No files found; no sound | [Assets](../docs/assets.md#how-a-game-finds-its-files) | 10 |

### Features

| Done | Start | Do | Right | Wrong | Details | Min. |
|:-:|---|---|---|---|---|--:|
| ☐ | `play gleamway`, controller plugged in | Play the whole game; OPTIONS; pause; CONTINUE | Everything in the list of its file. **No stop of picture or music at SAVING** | The game stands still at a save; a stutter in the hamlet (one frame took 24 ms) | [showcase](showcase.md) | 15 |
| ☐ | `play players`, then a **second controller** | ○ lightly and often; ✕ lightly and hard; START; pull one out | Both motors run and stop. A harder press makes a taller square. Each pad moves its own square | A motor that keeps running; a square that creeps or vanishes | [input2](input2.md) | 10 |
| ☐ | `play actors`, two controllers | Walk with both; ✕ again just before landing; pull pad 2 out while its stick is pushed | Player two stops when its pad is gone | It walks on for ever | [action-state](action-state.md) | 5 |
| ☐ | `play slots`, then `play launches` | Read the screen; ✕ quickly several times; then look into the console's own browser | Three lines, free room, the notice on screen before each write; folders with the gem icon | Notice too late or not there; an empty folder `slot-1` | [saves2](saves2.md) | 8 |
| ☐ | `play saves` **with no card in the slot from the start** | Read the output | It says at once `no memory card to write to` (its first check fails: that is right) | It hangs | [saves2](saves2.md) | 2 |
| ☐ | `play levels` | Watch twelve visits, then ✕ very quickly, also while the bar fills | Clean changes every time | Leftovers, white squares, magenta cubes, wrong textures, a crash | [levels](levels.md) | 5 |
| ☐ | `play doors` | Walk through both doors, back out and in again | Dark before the level changes; you stand at the right door | You see the change; you stand in a wall | [level-flow](level-flow.md) | 3 |
| ☐ | `play city` | Watch 11 s, walk the long street; d-pad for distance, pieces and fog | No stop when a tile arrives | Hitches; houses that change in plain sight; cars that flicker | [city](city.md) | 10 |
| ☐ | `play fields` | Watch 36 s, then run with the left stick | No jump at the seams; the beacon gets finer as you near | It vanishes for a frame; another tile's checker on the ground | [tiles](tiles.md) | 5 |
| ☐ | `play occluders` | Watch the walk, then □ for the lines, ✕ on and off | Nothing changes when you press ✕ | Things pop in at the corners of blocks; a red cross on something in sight | [occluders](occluders.md) | 6 |
| ☐ | `play draw-distance` | Watch the far edge | Whole pieces come in; the reed sways from its first frame | Flicker at the edge | [draw-distance](draw-distance.md) | 4 |
| ☐ | `play scene`, `play hopper`, `play bricks` | Walk and jump; fall in the water; lose three lives in `bricks` and press START | Feels right; the flag bends cleanly | Sticking to walls; two sounds a jump | [collision](collision.md), [examples-ecs](examples-ecs.md) | 8 |
| ☐ | `play bumps` | Watch 10 s, then walk into walls at an angle, onto the plate, off the ledge | It slides along walls; the door follows the plate | Shaking; a camera that jitters behind the wall | [collision](collision.md) | 5 |
| ☐ | `play motor`, then `play moves` | Crouch (○), stairs, jump; then dash (○), slide (□), plunge (✕ then △) | Up on the stick is always away from the camera; the walk comes back at once after a move | A curve while the camera turns; a stand-still after a dash | [motor](motor.md) | 7 |
| ☐ | `play guards`, then `play bot` | Sneak up behind the blue guard, get seen, run away | It chases, searches, goes home; the drone hangs still over you | It sees you from behind; the drone bobs | [sight](sight.md), [examples-ecs](examples-ecs.md) | 7 |
| ☐ | `play platformer` | Tap and hold ✕; jump late off the pit's edge; ladder; down and ✕ on a plank | Two jump heights; the late jump still works | Stuck in a tile; shaking on the ladder | [tile-body](tile-body.md) | 5 |
| ☐ | `play thicket` (**never run on a console**), 60 Hz | Watch 18 s; □ hoe, ○ jar; die and come back | Playable from end to end | Anything odd: it is the first time | [rules](rules.md) | 8 |
| ☐ | `play playground` (**never run on a console**), 60 Hz | Walk with the left stick, ○ runs, ✕ jumps, □ sets off the ram; go to every object | The text at the top names the nearest object; each does what it says | An object that does nothing; anything odd: it is the first time | [playground](playground.md) | 6 |
| ☐ | `play blast`, `play hitboxes`, `play projectiles`, 60 Hz | Every button, twice | The barrels go up one after the other; the red capsule only during the cut | The dummy behind the wall is hit | [blast](blast.md), [hits](hits.md) | 8 |
| ☐ | `play rope` | Watch 17 s; move the trolley, ✕, ○ | A dropped rope falls flat and lies still | Trembling; gaps where it bends; a rope that stands on its end | [rope](rope.md) | 5 |
| ☐ | `play embers`, best on a **tube TV** | Left stick, ✕ | Round soft dots, a glowing fire | Hard squares; white blocks; strong flicker of the smallest sparks (say how bad) | [particles](particles.md) | 4 |
| ☐ | `play lantern` | Watch two minutes | The sky slides without a seam; the shadow lies on the stairs in pieces | Shimmer; stripes in the shadow; a jump of the light | [sky-shadows-lights](sky-shadows-lights.md) | 4 |
| ☐ | `play fog`, `play mist`, `play mixes` | Watch | Far things go into the fog evenly; the glows are bright, the shades dark | Flicker; things missing in every second frame | [fog](fog.md), [blend-modes](blend-modes.md) | 5 |
| ☐ | `play extras`, then `play auto-lod` | Watch 10 s each | Cards face you all the way round; the rock changes twice, quietly | Sparkling edges; flicker at a change | [scene-extras](scene-extras.md), [auto-lod](auto-lod.md) | 4 |
| ☐ | `play states`, `play layers`, `play puppet` | Buttons as in the files | Poses blend | Poses that snap; arms left up in the back row, right | [anim-states](anim-states.md), [animation-layers](animation-layers.md), [program-size](program-size.md) | 6 |
| ☐ | `play tweens` | Watch; hold ✕ | Sixteen even rows; the red cube is wholly in the picture | A row that jumps; the cube cut off by the TV | [tween](tween.md) | 3 |
| ☐ | `play targets`, then `play aim-targets` | L2 and turn slowly past a target | The aim is drawn on gently | Shivering; flipping between two targets | [aim-assist](aim-assist.md) | 4 |
| ☐ | `play debugs` | SELECT + L1 + R1; SELECT + L2 + R2; SELECT + START | Small text you can read; a smooth flight; the game stands still | Text off the edge; tearing; lines that flicker badly | [debug](debug.md) | 6 |
| ☐ | `play lifecycle` | START, ✕ three times, START | The left list changes only when a state changes | A list that runs on by itself | [lifecycle](lifecycle.md) | 3 |

No notes ask for more than a quick look at these, a minute each: `gallery`, `ledges`,
`climb`, `feet`, `ragdoll`, `sweeps`, `walker`, `aim`, `workflow`, `forage`, `sparks`.

### Rarities

| Done | Start | Do | Right | Wrong | Details | Min. |
|:-:|---|---|---|---|---|--:|
| ☐ | `play gamepad`, then `play players` | With a PS1 pad without sticks, and with a DualShock 1 | Buttons work; the DualShock 1 rumbles | Not seen at all | [input2](input2.md) | 5 |
| ☐ | `play players` with a `panic!` put in while ○ is held | Hold ○ | The motors stop when the program ends | They keep running (pull the plug of the pad) | [input2](input2.md) | 5 |
| ☐ | `play display`, changed to 60 Hz | Watch the bar. Note the cable | Same pace as at 50 Hz | No colour (known over composite); not centred | [display](display.md) | 5 |
| ☐ | `play stress`, with the frame clock put in | Add meshes until frames are missed | Slow motion, evenly | Jumps | [display](display.md) | 5 |
| ☐ | `play bigvram` | Look once | Three framed tiles in a row, a ball below | Wrong textures | | 1 |
| ☐ | The starter: `./x new tcheck`, `play tcheck`, then remove it | Walk | As `scene` | | [collision](collision.md) | 5 |
| ☐ | An NTSC console, if one can be borrowed | `display`, `rope`, `lifecycle`, `tiles` | All pass, with colour | | [display](display.md) | 20 |

Not a console matter, but also waiting for a person: the web page in real browsers and the
window on Linux ([loose-ends](loose-ends.md)), stereo in a browser ([audio2](audio2.md)), a
trigger made in Blender ([collision](collision.md)).

### Only if you say yes: this can lose something

We do none of these by ourselves. Use a card that holds nothing anyone wants.

| Yes? | What | What can be lost | Right | Details |
|:-:|---|---|---|---|
| ☐ | Switch the console **off while a save is written**, several times | The save being written; at worst the whole card | With two copies the save before always loads. Needs a small game that uses them | [saves2](saves2.md) |
| ☐ | Pull the **card out during a write** | The same | The game says so and goes on | [saves2](saves2.md) |
| ☐ | A **full** card | Room and saves on that card | `CardFull`, and nothing lost | [saves2](saves2.md) |
| ☐ | An **unformatted** card | Everything on that card, to get it unformatted | `NotFormatted`, no hang | [saves2](saves2.md) |
| ☐ | Delete the test folders in the console's browser | Those saves; a wrong press deletes another | Only they are gone | [saves2](saves2.md) |

`slots`, `saves`, `launches` and `gleamway` write small saves of their own in every
run, in folders of their own. That is the one thing they do to a card.

## 3. Runs that answer in text

We do these through the network: `./x ps2 <name> --release --test`, one at a time. The
result is PASS or FAIL, the number of checks, and sometimes a checksum of the picture.

**Everything runs once more**, because these changed for every game after the first sweep of
27 December 2026: the wait for the TV forgets every blank that has passed, the sound driver
is started when the sound opens, and in 2D a place a hair short of a whole pixel counts as
that pixel. The rules of a game also left the engine, and the loader was cut into small
parts.

A checksum is the picture on a **PAL console**. If it is another one, first find out where
the picture differs. Text and sprites may move by a pixel because of the 2D change; that is
the place to look first. Do not change a number before knowing why.

### First: never run, failed the last time, or changed since

| Done | Example | Checks | Checksum | Why |
|:-:|---|--:|---|---|
| ☐ | `tiles` | 29 | **must be 0xce0df874** | 28 the last time (0x3cd5d037). The 2D fix was made for it |
| ☐ | `cameras` | 20 | | 17 the last time. Dead zone and angles mended |
| ☐ | `thicket` | 29 | | Never run. 60 Hz |
| ☐ | `playground` | 23 | | Never run. 60 Hz; everything set up in Blender |
| ☐ | `gleamway` | 33 | | 32 the last time: a frame of play was too long. Saves and settings are in the background now; the hamlet's 24 ms may still fail ([showcase](showcase.md)) |
| ☐ | `slots`, twice | 24 | | 21 before; three checks of two copies are new |
| ☐ | `saves` | 12 | | Passed, then changed (exit, reading) |
| ☐ | `launches`, twice | 6 | | Its save goes another way now |
| ☐ | `city`, twice | 25 | 0x414053cd was the number before its tour changed ("all of it as one number"): the same twice is what counts | 23 the last time, with the new loader ([city](city.md)) |
| ☐ | `fields`, twice | 15 | | A rule of the loader changed after it passed |
| ☐ | `streaming` | 10 | | The same. It says nothing for 41 s |
| ☐ | `lod` | 8 | | 7 with the new loader, before its check was mended |
| ☐ | `hitboxes`, `projectiles` | 12, 17 | | The rules moved out. 60 Hz |
| ☐ | `reactions`, `blast` | 19, 26 | | The same |
| ☐ | `moves` | 25 | | The same |
| ☐ | `ragdoll` | 10 | | The console stopped answering at its last run |
| ☐ | `blends` | 3 | writes `blends.txt` and 14 pictures | Never run: a measurement ([blend-modes](blend-modes.md)) |
| ☐ | `bilin` | 3 | writes 51 pictures, 26 MB | Never run: a measurement. Its third check may fail, and that is a result ([bilinear](bilinear.md)) |

### Then the ones with a known picture

| Done | Example | Checks | Checksum | Note |
|:-:|---|--:|---|---|
| ☐ | `quads` | 8 | 0x3d83e41d | The same on a PC |
| ☐ | `sprites` | 12 | 0x8ed348e4 | The same on a PC |
| ☐ | `pictures` | 11 | 0xdd665415 | The same on a PC |
| ☐ | `cubes` | 10 | 0x97fc3c44 | The same on a PC |
| ☐ | `triangle` | 5 | 0x22115fbb | The same on a PC |
| ☐ | `extras` | 19 | 0x83e7f05f | A PC: 0x45d6fbfa |
| ☐ | `fog` | 11 | 0x619d5df7 | A PC: 0x6f0844ce. Keep `fog.raw` |
| ☐ | `mist` | 17 | 0xf58a2089 | A PC: 0xcc39bd58. Keep `mist.raw` |
| ☐ | `mixes` | 40 | 0xc2849311 | The same on a PC |
| ☐ | `lantern` | 24 | 0xf665ce05 | A PC: 0x2d78eb58. Keep `lantern.raw` |
| ☐ | `levels` | 20 | 0x84c22d6b | Depends on the drawing order: write it down, do not pin it. Its loader changed |
| ☐ | `models` | 7 | 0x5bdf3f20 | Differs on a PC |
| ☐ | `bigvram` | 9 | 0xdd0c3428 | The same on a PC with 4 MB |
| ☐ | `embers` | 33 | 0xe2eb94a1 | The same on a PC |
| ☐ | `display` | 16 | 0x5b06ff85, then 0x14153c84 | The same on a PC |
| ☐ | `dusk` | 23 | 0x2a5386ca | Differs on a PC |
| ☐ | `debugs` | 41 | 0xeb09d4d6 | |
| ☐ | `scene` | 18 | 0x41a4a728 in one run | Real clock: may differ from run to run |

### Then the rest

The number is the checks a console counts.

- ☐ **Sound and music:** `beep` 2, `music` 6, `jukebox` 11, `echoes` 18.
- ☐ **Games:** `rally` 8, `hopper` 12, `bricks` 8, `forage` 10, `bot` 14.
- ☐ **Moving and hitting:** `bumps` 19, `sweeps` 12, `walker` 15, `motor` 16, `platformer`
  23, `ledges` 11, `climb` 9, `targets` 16, `aim` 10, `aim-targets` 11, `guards` 21, `rope`
  18 (`points 0xe1e672f4`).
- ☐ **Models and distances:** `gallery` 12, `puppet` 10, `feet` 11, `layers` 10, `states` 20,
  `auto-lod` 9, `draw-distance` 23, `occluders` 22, `workflow` 38, `doors` 16.
- ☐ **Screens and time:** `screens` 19, `menu` 6, `tweens` 22, `sparks` 7, `lifecycle` 35.
- ☐ **Input and files:** `gamepad` 4, `players` 14, `actors` 16, `assets` 8, `files` 6.
- ☐ **Measuring programs:** `selftest` 28, `vu1test` 28, `ecs-bench` 3, `stress` 5,
  `trial-own` 12, `trial-bullet` 12, `shades` 1, `texels` 2 (the last two were not in the
  sweep of 27 December).
- ☐ **No count:** `hello`, `threads` and `spin` end with status 0 (`spin` then hangs on
  purpose); `oops` must fail, with status 101 or 102.

### After that

- ☐ **Debug builds** (`./x ps2 <name> --test`; they check for overflow): `mixes`, `embers`,
  `lantern`, `tweens`, `slots`.
- ☐ **At 60 Hz.** The console puts it out when a game asks. These follow the console's own
  50 Hz and have not run at 60: put `region: Some(Region::Ntsc)` into the
  `DisplaySettings` of a scratch copy of `lifecycle`, `actors`, `motor`, `guards`, `bot`,
  `city`, `rope`, `screens`, `tweens`, `mixes`. A check of a place or a time may fail there
  because the script counts frames: then the script wants changing, not the engine.
- ☐ **Every build setting with its verdict**: the command is in
  [program-size](program-size.md).
- ☐ **A game outside the checkout**, and the report of a console build:
  [loose-ends](loose-ends.md).

## 4. Measurements that would be nice

In this order. Each file says how, and into which page of the docs the number goes.

1. **Loading from a disc and from a USB stick** ([tiles](tiles.md), [levels](levels.md),
   [level-flow](level-flow.md), [city](city.md)). It decides how far ahead a world must
   load. `fields` must first learn to show its figures on the screen.
2. **What 200 colliders cost.** Known now: 1.28 ms, three times the estimate. Find out why
   ([collision](collision.md)).
3. **Many copies of a thing.** Known now: 500 crates take 18.8 to 21.8 ms and do not fit a
   frame ([scene-extras](scene-extras.md)).
4. **Making occlusion cheaper**: 1.9 to 4.8 ms now ([occluders](occluders.md)).
5. **Where Pebble Rally's time went**, from 6.45 to 6.92 ms, and the engine's empty frame
   ([program-size](program-size.md)).
6. **The sound mixer** by voice, mono and stereo, and a crossfade: decides about compressed
   sounds ([audio2](audio2.md)).
7. **The chip's arithmetic**: blending (`blends`, [blend-modes](blend-modes.md)), fog
   ([fog](fog.md)), smoothed textures (`bilin`, [bilinear](bilinear.md)). Also why `models`
   and `dusk` differ between a PC and a console: it needs the console's pictures; the last
   bit of a texture gradient and depth across a triangle are still unmeasured.
8. **Crowds**: walkers ([motor](motor.md)), bodies on a tile map ([tile-body](tile-body.md)),
   lookers ([sight](sight.md)), input states ([action-state](action-state.md)), projectiles
   and healths ([hits](hits.md)), reactions ([reactions](reactions.md)), rules
   ([rules](rules.md)), guards on bones and settling a level ([workflow](workflow.md)).
9. **Light and shadow**: 10 and 50 fitted shadows, 1 to 16 point lights
   ([sky-shadows-lights](sky-shadows-lights.md)); `dusk` with fog ([fog](fog.md)).
10. **Animation**: layers ([animation-layers](animation-layers.md)), the state tables
    ([anim-states](anim-states.md)), resting figures ([draw-distance](draw-distance.md)), the
    statue near and far ([auto-lod](auto-lod.md)).
11. **Draw order of solid meshes.** Solid meshes keep the order they come in and only
    see-through ones are sorted, by a partition that moves solid × see-through elements in
    the worst case. Time a scene with hundreds of both.
12. **Small ones**: a camera's ray and shake ([camera](camera.md)), aim assist
    ([aim-assist](aim-assist.md)), lines of the debug drawing ([debug](debug.md)), a fade
    ([ui](ui.md)), 2D things off the screen ([2d](2d.md)), a rope of 31 segments
    ([rope](rope.md)), single frames of a blast ([blast](blast.md)).
