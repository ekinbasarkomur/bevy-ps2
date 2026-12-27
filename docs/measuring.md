# The measuring examples

Small programs that measure or diagnose one thing on the console: the triangle
rate, the vector unit's program, the cost of Bevy's ECS, video memory, texture
sampling. Each has a section here.

## The examples of this chapter

### The `triangle` example

#### What it shows

The first picture: a shaded triangle and a flat rectangle on a dark blue background. Then
it reads the framebuffer back and checks pixels exactly.

#### Picture

![The example triangle on screen](images/examples/triangle.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc triangle --run` |
| In a browser | `./x web triangle --run` |
| On a console | `./x ps2 triangle --release --run` |
| Its checks | `./x pc triangle --test`, `./x web triangle --test`, `./x ps2 triangle --release --test` |

#### Controls

None: it draws, checks and ends.

#### What it checks

5 checks (`./x pc triangle --test`); the program prints each with `ok` or `FAIL`:

- corner is background
- bottom-right is background
- rectangle inside is orange
- rectangle edge is exclusive
- triangle centre is blended, not background

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 51 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 52 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/triangle/src/lib.rs`.

#### See also

- Guide: [Checking the picture](testing.md#checking-the-picture)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `vu1test` example

#### What it shows

The vector unit step by step: it runs both of the unit's programs (one white light;
coloured lights) on a few triangles, compares what they wrote with the Rust reference, and
checks the picture.

#### Picture

![The example vu1test on screen](images/examples/vu1test.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc vu1test --run` |
| In a browser | `./x web vu1test --run` |
| On a console | `./x ps2 vu1test --release --run` |
| Its checks | `./x pc vu1test --test`, `./x web vu1test --test`, `./x ps2 vu1test --release --test` |

#### Controls

None: it runs its steps and ends.

#### What it checks

20 checks in a run on a PC (`./x pc vu1test --test`); the program prints each with `ok` or
`FAIL`:

- VU1 accepts its program
- VU1 ran the batch
- VU1 and the GS are idle afterwards
- a batch with coloured lights knows it
- the batch says what its program will send
- VU1 ran the lit batch
- VU1 and the GS are idle after the lit batch
- VU1 takes the programs with fog
- VU1 takes the programs with fog
- red triangle at the centre
- green triangle up and to the right
- a surface turned from the light is half as bright
- a triangle facing away is not drawn
- triangles reaching in front of near, beyond far, or off to the side are skipped
- a triangle crossing the far distance is still drawn
- a lit surface adds its lights' colours to the sky's and the ground's
- a tilted surface gets each light by how it faces it, and more sky than ground
- light stronger than full stops at full, times the corner's own colour
- the lit program skips what faces away or reaches outside
- background elsewhere

The source has 25 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Fog by distance](effects/fog.md) | `Fog` at `src/lib.rs` line 252 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 26 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/vu1test/src/lib.rs`.

#### See also

- Guide: [Architecture](ARCHITECTURE.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `ecs-bench` example

#### What it shows

How much Bevy costs on the PS2: the frame time and memory of Bevy's `App` and ECS, empty
and then with 1000 and 5000 moving entities.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ecs-bench --run` |
| In a browser | `./x web ecs-bench --run` |
| On a console | `./x ps2 ecs-bench --release --run` |
| Its checks | `./x pc ecs-bench --test`, `./x web ecs-bench --test`, `./x ps2 ecs-bench --release --test` |

#### Controls

None: it prints its lines and ends.

#### What it checks

3 checks (`./x pc ecs-bench --test`); the program prints each with `ok` or `FAIL`:

- 5000 entities exist
- movement system updated every entity
- empty frame fits a 60 Hz budget

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 37 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/ecs-bench/src/lib.rs`.

#### See also

- Guide: [What things cost](performance.md#what-things-cost)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `stress` example

#### What it shows

A 3D load test: a grid of turning cubes or balls, and where each frame's time went, on
screen and once a second on the output.

#### Picture

![The example stress on screen](images/examples/stress.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc stress --run` |
| In a browser | `./x web stress --run` |
| On a console | `./x ps2 stress --release --run` |
| Its checks | `./x pc stress --test`, `./x web stress --test`, `./x ps2 stress --release --test` |

#### Controls

D-pad up and down: more or fewer meshes (16 to 256). Cross: cubes or balls. Triangle: move
the camera in, so that part of the grid leaves the view. In a test and on a console a
script plays the first seconds.

#### What it checks

5 checks (`./x pc stress --test`); the program prints each with `ok` or `FAIL`:

- 16 cubes: every mesh and every triangle is counted
- 64 cubes likewise
- 36 balls likewise
- with all of the grid in view nothing is skipped or cut on the main CPU
- with the camera moved in, meshes outside the view are skipped

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 119 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 85 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 126 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 126; `GamepadButton` at line 159 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 127 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 202; `Camera3d` at line 108 |
| [Materials](models/materials.md) | `.smooth` at `src/lib.rs` line 203 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 324 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`MeshId`](reference.md#meshid),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/stress/src/lib.rs`.

#### See also

- Guide: [Measure first](performance.md#measure-first)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `bigvram` example

#### What it shows

More video memory than a PS2 has, on a PC and in a browser. With 8 MB it loads seventeen
textures, over 4 MB of them; with a PS2's 4 MB it loads three. Every texture is shown as a
tile and read back.

#### Picture

![The example bigvram on screen](images/examples/bigvram.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bigvram --run` |
| In a browser | `./x web bigvram --run` |
| On a console | `./x ps2 bigvram --release --run` |
| Its checks | `./x pc bigvram --test`, `./x web bigvram --test`, `./x ps2 bigvram --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

9 checks in a run on a PC (`./x pc bigvram --test`); the program prints each with `ok` or
`FAIL`:

- free video memory went down by the textures' size
- the textures alone are more than a PS2's video memory
- video memory is not taken from the game's RAM
- all tiles and the ball are drawn
- the first texture shows its colour
- every texture shows its own colour
- the last texture (a palette one, last in video memory) shows its colour
- a 3D mesh shows the last 32-bit texture
- background between the tiles

The source has 10 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](2d.md#sprites) | `Sprite` at `src/lib.rs` line 136; `TextureId` at line 112 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 154 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 58 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 168 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 147; `Camera3d` at line 142 |
| [Materials](models/materials.md) | `.textured` at `src/lib.rs` line 149 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 172 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Sprite`](reference.md#sprite), [`Text`](reference.md#text),
  [`TextureId`](reference.md#textureid). Crates under them: `ps2-rt`, `ps2-gs`,
  `ps2-image`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet. There it is the 4 MB case.

#### Files

`examples/bigvram/src/lib.rs`.

#### See also

- Guide: [More video memory than a PS2
  has](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `shades` example

#### What it shows

A measuring program: it draws one shaded triangle after another and writes each picture to
the development machine, so that the way a real console steps colours across a triangle
could be built into the software model of the graphics chip.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc shades --run` |
| In a browser | `./x web shades --run` |
| On a console | `./x ps2 shades --release --run` |
| Its checks | `./x pc shades --test`, `./x web shades --test`, `./x ps2 shades --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

1 checks in a run on a PC (`./x pc shades --test`); the program prints each with `ok` or
`FAIL`:

- every picture was written

That every picture was written. It is a measuring program, and the sweeps of every example
on a PC and on the web leave it out.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 265 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 280 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/shades/src/lib.rs`.

#### See also

- Guide: [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `texels` example

#### What it shows

A measuring program: it draws textured triangles over a texture whose every point says
where it is, and writes each picture to the development machine, to work out which point
of a texture each pixel takes.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc texels --run` |
| In a browser | `./x web texels --run` |
| On a console | `./x ps2 texels --release --run` |
| Its checks | `./x pc texels --test`, `./x web texels --test`, `./x ps2 texels --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

2 checks in a run on a PC (`./x pc texels --test`); the program prints each with `ok` or
`FAIL`:

- every picture was written
- every probe picture was written

That every picture was written. It is a measuring program, and the sweeps of every example
on a PC and on the web leave it out.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 258 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 293 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/texels/src/lib.rs`.

#### See also

- Guide: [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `blends` example

#### What it shows

A measuring program for blending: it draws grids of blended pixels, reads them back and
compares every one with the blend formula of the software model. Run on a console, it is
the measurement that formula still needs.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc blends --run` |
| In a browser | `./x web blends --run` |
| On a console | `./x ps2 blends --release --run` |
| Its checks | `./x pc blends --test`, `./x web blends --test`, `./x ps2 blends --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

3 checks (`./x pc blends --test`); the program prints each with `ok` or `FAIL`:

- every picture and the list were written
- ordinary transparency is as it was measured (the control)
- every blended pixel is what the documented formula says

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 287 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `.ground` at `src/lib.rs` line 240 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 328 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/blends/src/lib.rs`.

#### See also

- Guide: [What is not confirmed](effects/blend-modes.md#what-is-not-confirmed)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `bilin` example

#### What it shows

A measuring program for smoothed (bilinear) textures, which the engine does not offer yet:
it draws each probe smoothed and again with its texture coordinates, to be dumped from a
console and fitted with `tools/fit-bilinear.py`.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bilin --run` |
| In a browser | `./x web bilin --run` |
| On a console | `./x ps2 bilin --release --run` |
| Its checks | `./x pc bilin --test`, `./x web bilin --test`, `./x ps2 bilin --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

3 checks (`./x pc bilin --test`); the program prints each with `ok` or `FAIL`:

- every picture and the list were written
- unsmoothed pictures agree with the places read back (the controls)
- every smoothed pixel is what the candidate says

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](2d.md#sprites) | `Sprite` at `src/lib.rs` line 94 |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 765 |
| [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) | `Shape` at `src/lib.rs` line 90 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 854 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/bilin/src/lib.rs`.

#### See also

- Guide: [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `threads` example

#### What it shows

A diagnostic: it lists the threads alive on the console and their priorities, which
decides the priority a program must run at.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc threads --run` |
| In a browser | `./x web threads --run` |
| On a console | `./x ps2 threads --release --run` |
| Its checks | `./x pc threads --test`, `./x web threads --test`, `./x ps2 threads --release --test` |

#### Controls

None: it prints its lines and ends.

#### What it checks

No named checks. None: it lists the threads and reports success

#### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/threads/src/lib.rs`.

#### See also

- Guide: [Running tests](testing.md#running-tests)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `spin` example

#### What it shows

A program that hangs on purpose: after reporting, it loops for ever. It proves that a
stuck program cannot lock up the console: any other console test run after it must still
work.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc spin --run` |
| In a browser | `./x web spin --run` |
| On a console | `./x ps2 spin --release --run` |
| Its checks | `./x pc spin --test`, `./x web spin --test`, `./x ps2 spin --release --test` |

#### Controls

None.

#### What it checks

No named checks. None: it reports success, then hangs

#### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/spin/src/lib.rs`.

#### See also

- Guide: [The protocol](testing.md#the-protocol)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
