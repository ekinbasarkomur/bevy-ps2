# The graphics chip: memory, filling and effects

Part of [Optimising for the console](README.md). This page is about the console's
**graphics chip** (the Graphics Synthesizer, or GS): what it can and cannot do, how to
spend its 4 MB of video memory, how to keep it from filling the same pixel too many
times, and the picture effects a game of its time made with it. Read it when the
[frame counters](README.md#the-frame-counters) show a `vu1_wait_micros` that drops once
see-through surfaces and particles are turned off, when video memory runs out, or when
you want an effect and need to know what it costs.

**Status:** of the eighteen techniques here, two are in the engine and run on a console
(the 16-bit depth rule, the blob shadow), one is built and only run on a PC and the web
(blend modes), eight are partly built and seven are not built. The
[status table](status.md) has them all.

**Where the numbers come from.** *(console)*: measured on a PlayStation 2, from the
[changelog](../../CHANGELOG.md) or [Performance](../performance.md). *(calculation)*:
worked out from the chip's sizes. *(estimate)*: not measured. Many effects on this page
are the catalog's *assessment* of how a technique would be done on this console; they
have not been tried here, and say so. "Used in" names only games and documents whose
source was read (on 2026-12-19); see [Sources](README.md#sources).

## What the GS does and cannot do

The chip turns triangles and rectangles into pixels with fixed, switchable steps; it
cannot run a program per pixel.

- **Runs on:** the graphics chip.
- **For:** knowing which effects are cheap and which cannot be done.
- **Our status:** **built, run on a console**: the engine's depth buffer is 16 bits and
  the rule that follows from it is written ([Performance](../performance.md#3d),
  [Roadmap](../ROADMAP.md#known-limits-and-risks)). No counter for flickering surfaces.
- **Used in:** no sourced example.

**How it works.** For each pixel the chip can read a texture, multiply by the corner's
colour, mix towards the fog colour, test depth, mix with the colour already there, and
write. Each step is a setting, on or off. Three things follow:

- **Filling is very fast.** Simple pixels are written very quickly, so drawing the same
  geometry twice is a normal way to get an effect ([multi-pass](#multi-pass-drawing-and-water)).
- **One texture at a time.** Two textures cannot be mixed in one pass; a second texture
  means drawing the geometry a second time.
- **4 MB of video memory** hold the screen buffers, the depth buffer and every texture.

```
 per-vertex work  → VU1 (a program: cheap)
 per-pixel work   → a texture made ahead of time, or one more drawing pass;
                    if it is neither, it cannot be done (see "What does not carry over")
```

**The 16-bit depth rule.** With 16 bits of depth, keep the camera's far distance within
about 200 times its near distance, or distant surfaces flicker through each other. The
cure is to move the near distance out, bring the far distance in, and hide the distance
with fog.

## Palette textures, 8-bit and 4-bit

A texture keeps, for each pixel, a number into a table of colours instead of the colour
itself.

- **Runs on:** the converter (reducing colours); the graphics chip (looking up the table
  at no cost).
- **For:** video memory filling with textures.
- **Our status:** **partly built.** 8-bit (256 colours) is the default and has run on
  consoles since early versions; a `.full.png` name keeps full colour
  ([Performance](../performance.md#2d)). 4-bit (16 colours) is not built (searched
  `PSMT4`: none; [Roadmap](../ROADMAP.md#ongoing)). Counters:
  `Display::free_texture_kb()` and the [build report](../performance.md#the-build-report).
- **Used in:** Sony's 2003 talk advises it: "Use palletised textures when possible …
  Good quantitiser is essential" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf),
  slide 23). That is advice, not a count of games.

**How it works.**

| Format | A pixel | Table | 256 × 256 texture |
|---|---|---|---|
| Full colour | 4 bytes | none | 256 KB |
| 8-bit palette | 1 byte | 256 colours, 1 KB | 64 KB + 1 KB |
| 4-bit palette | half a byte | 16 colours | 32 KB + a little |

In 3D about 0.9 MB of video memory is left for textures, so this matters a lot. A good
palette maker groups the picture's colours and spreads the leftover error to the
neighbouring pixels (dithering); at 16 colours that decides how it looks.

**Costs.** Bands in smooth gradients. Sixteen colours are enough for a texture of one
family of colours (grass, stone, wood).

## A narrow frame buffer, half-height buffers

Make the screen buffers smaller, so more video memory is left for textures and fewer
pixels are filled.

- **Runs on:** the graphics chip.
- **For:** video memory full; filling as the limit.
- **Our status:** **not built.** A 512-wide buffer was "looked at with the display
  options and left out, because it is not a contained change"; what it would take is
  written down ([Roadmap](../ROADMAP.md#010x--a-better-picture-for-free)). Half-height
  buffers are on the ongoing list ([Roadmap](../ROADMAP.md#ongoing)). Counters:
  `Display::free_texture_kb()`, the build report.
- **Used in:** not common, by Sony's own count: of the games Sony's engineers looked at
  over two years, "95% were using full height buffers"
  ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 13).

**How it works.** Today two 640 × 512 buffers of 32 bits take 2.5 MB of the 4 MB.

- *Narrow buffer.* Keep 512 pixels across instead of 640 and let the TV stretch it. A
  tube TV is not sharp across anyway. 1.5 MB is left for textures instead of 0.9, and a
  fifth fewer pixels are filled *(calculation)*.
- *Half height.* A TV shows only half the lines each time it refreshes (the odd or the
  even ones). Keep the buffer at that half height and draw it anew each refresh: about
  1.25 MB freed *(calculation, from the roadmap)*. The condition: the game must draw a new
  frame every refresh, or the same half picture is shown twice and the picture jumps by
  a line.
- *16-bit buffer.* Two bytes a pixel: colour bands and less precise blending.

## Mipmaps and bilinear filtering

Mipmaps are smaller copies of a texture for far surfaces; bilinear filtering mixes the
four nearest texture pixels for near ones.

- **Runs on:** the graphics chip; the converter (making the copies).
- **For:** far textured ground shimmering, near textures blocky.
- **Our status:** **partly built.** For bilinear filtering, the measuring program
  (`examples/bilin`, 51 probes), a fitting script and a candidate in the software model
  that nothing can turn on are written; nothing is measured yet
  ([Roadmap](../ROADMAP.md#010x--a-better-picture-for-free), point 5). Mipmaps are not
  built (`crates/ps2-softgs/src/lib.rs:17`, "Not yet: … mipmaps"). No counter for
  shimmering.
- **Used in:** no sourced example.

**How it works.** Far away, one screen pixel covers many texture pixels; the chip reads
only one, and a different one when the camera moves: that is the shimmer. Mipmaps are
copies at half, a quarter, an eighth of the size, made ahead of time; the chip picks one
by distance. A small copy also fits the chip's texture cache better, so filling gets
faster. All the copies together add a third to the texture's memory.

**Why it waits here.** This project wants the PC and the console to draw the same
pixels. The chip's filtering and its choice of copy cannot be put into the software
model until they are measured on a console.

## Uploading textures within the frame, sorting by texture

Keep textures in main memory and treat video memory as a cache: upload a texture just
before the meshes that use it, drawn one after another.

- **Runs on:** main CPU, the data path to the graphics chip (GIF), the graphics chip.
- **For:** a level whose textures do not fit in video memory.
- **Our status:** **not built.** Textures stay in video memory from load to unload
  ([Performance](../performance.md#the-build-report)). Counter:
  `Display::free_texture_kb()`; nothing counts upload time.
- **Used in:** Sony's 2003 talk lists "texture syncing" (waiting for a texture still
  being uploaded) among the "common techniques used in most games", and advises a
  double-buffered texture area in video memory
  ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slides 18, 19, 24).
  No source was found for sorting by texture.

**How it works.**

1. Textures are kept in the 26 MiB heap.
2. Just before a mesh is drawn, its texture is copied into video memory if it is not
   there; most stay from frame to frame.
3. When there is no room, the one unused for the longest is thrown out.
4. For this to work, drawing is sorted by texture, so that all meshes with one texture
   come one after another; otherwise textures go back and forth all the time.

**Costs.** Upload time comes out of the frame. Sorting fights with see-through surfaces,
which must be drawn back to front.

**How the repository differs.** The engine does not sort by texture at all: solid meshes
are drawn in the order they come in, on purpose, so that two surfaces at the same depth
always come out the same (`crates/bevy_ps2/src/render3d.rs:1345-1365`; changelog 0.11.0,
Housekeeping). Only see-through meshes are sorted, by distance.

## Fewer see-through surfaces, and a particle budget

Every see-through layer makes the chip read, mix and write the same pixel again; keep
them few, and give all effects one shared budget of particles.

- **Runs on:** the graphics chip (filling); the main CPU (the budget).
- **For:** the frame rate falling apart during an explosion.
- **Our status:** **partly built.** Each `Emitter` has a fixed capacity and at most
  4,096 particles are drawn a frame (`Emitter::MOST`,
  `crates/bevy_ps2/src/particles.rs:169`; more are dropped, not an error); the rules on
  large blended areas are written ([Performance](../performance.md#2d)). A shared budget
  that scales effects by distance is not built. Counters: `particles`,
  `vu1_wait_micros`; nothing counts filling.
- **Used in:** Sony's 2003 talk: "Often stalls on big polygons – Subdivide when possible
  (e.g. particles)" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf),
  slide 20). The shared budget is SimonDev's account of a later game's prototype: "I put a hacky
  throttle on the effects … pulled from a shared budget"
  ([SimonDev, optimisation](cpu-and-memory.md#sources)); no PS2 game is named.

**Why it happens.** A solid pixel is written once; what is behind it fails the depth
test. A see-through pixel must be read, mixed and written back, and ten layers mean the
same pixel ten times. Particles are exactly that: large, see-through and stacked.

**How a particle budget works.** The total number of particles is one fixed pool. Each
effect asks for what it wants; the budget gives it a share by how full the pool is and
how far the effect is from the camera: near and important effects get more, far ones
less. One explosion or a hundred, the cost stays the same. Also: keep particles small,
fade those that come very close to the screen, keep full-screen see-through layers (a
fade to black) short.

**How the repository differs.** A hard cap per emitter and per frame, dropping silently,
instead of a shared, distance-weighted share.

## Blend modes

Choose how a pixel joins the colour behind it: over it, added to it, or taken from it.

- **Runs on:** the graphics chip.
- **For:** light, fire and glows that look wrong as ordinary see-through surfaces.
- **Our status:** **built, not run on a console.** `Blend::Add`, `Blend::Subtract`
  (`crates/bevy_ps2/src/render.rs:47`); the arithmetic is from the chip's documentation,
  and `examples/blends` is the console measurement still to do. Changing the mode
  between meshes waits for VU1 to finish its queue
  ([Roadmap](../ROADMAP.md#010x--a-better-picture-for-free), point 1). The wait is inside
  `vu1_wait_micros`. Guide: [Effects](../effects.md#glow-additive-and-subtractive-blending).
- **Used in:** no sourced example.

**How it works.**

| Mode | Result | For |
|---|---|---|
| Over | background and object mixed by the object's opacity | glass, ordinary see-through |
| Additive | background + object, stopping at white | glow, fire, sparks, beams |
| Subtractive | background − object, stopping at black | dark smoke, shade, ink |

Light does not cover a wall; it adds to it. With additive blending the order of drawing
does not matter (adding does not care about order), which frees particles from sorting.

**What is left.** Carrying the mode inside a VU1 batch, and sorting draws by mode, would
remove the wait when the mode changes.

## Fog

Mix each pixel towards one colour by its distance, and stop drawing where the fog is
full.

- **Runs on:** VU1 (a fog value per corner) and the graphics chip (the mix per pixel, a
  fixed step: free).
- **For:** far distance that is both dear and ugly (things popping up at the horizon).
- **Our status:** **built, run on a console** (`examples/city`; its picture not compared). `Fog`, `NoFog`
  (`crates/bevy_ps2/src/render3d.rs:1073`) work on a PC and the web. On a console the
  first frame with fog loads the two fog programs (`Vu1::load_fog_programs`,
  `crates/ps2-gs/src/vu1.rs:1304`) and fogged meshes go to the vector unit; the programs
  are checked on a model of the vector unit, not on a console (`console-todo/fog.md`).
  The chip's fog arithmetic is not measured. Guide: [Effects](../effects.md#fog),
  example `examples/fog`.
- **Used in:** the first Silent Hill (on the first PlayStation): "Konami used the
  draw-distance deficiency to chilling effect by enveloping the environment in
  atmospheric fog" (Edge Awards 2000, as quoted by
  [Wikipedia](https://en.wikipedia.org/wiki/Silent_Hill_%28video_game%29); no developer
  source was found).

**How it works.** How much light is left after passing through a medium is
`exp(−absorption × distance)`: the classic fog sum. It only needs each point's distance.
The VU1 program already works out every corner's depth; from it, it makes a fog value
(0 full fog, 255 none) and sends it with the corner. The chip spreads the value across
the triangle and mixes every pixel towards the fog colour by it.

The engine's fog is linear: none before a start distance, full after an end distance.
The exponential form looks more natural and needs an approximation of `exp` per corner.
The distance is depth straight ahead, not the length of the line of sight, so fog at the
edges changes a little when the camera turns on the spot.

**Why it is an optimisation.** Pull the camera's far distance in to where the fog is
full, and nothing beyond is drawn. Hide level-of-detail switches and impostors inside
the fog. Make the sky's colour at the horizon the fog's colour and the ground joins the
sky without a seam ([Effects](../effects.md#2-make-the-horizon-join)).

**Costs.** 73 cycles a triangle instead of 70, 85 instead of 82 *(on the model of the
vector unit; the frame time on a console is not measured)*. 1.8 KB of program, only in
a game with fog.

**How the repository differs.** The catalog places fog on a branch; it is merged. And on
a console, fogged meshes on the CPU (the first frame, before the programs are loaded)
and scrolled meshes in a game without fog are counted under `cpu_reasons[1]` together
with mirrored ones, so the counters cannot tell fog apart.

## Blob shadow

A dark, soft round picture on the floor under a character, from one look-down at the
ground.

- **Runs on:** main CPU (the ground query, a few triangles) and the graphics chip.
- **For:** a character that seems to float without a shadow, where a real shadow is too
  dear.
- **Our status:** **built, run on a console** (the flat shadow: `dusk`, two shadows,
  4.5 ms a frame *(console)*); the fitted shadow, which bends over an edge, is **built,
  not run on a console** (`BlobShadow::fitted()`, 9 to 25 floor look-ups).
  `crates/bevy_ps2/src/render3d.rs:957`. Guide:
  [Light, shadows and sky](../lighting.md#3-a-shadow-under-moving-things).
- **Used in:** no sourced example.

**How it works.** Ask the level for the ground under the character. At the hit point,
draw a round texture, dark in the middle and see-through at the edge, tilted to the
ground's slope (subtractive or ordinary blending). Shrink and fade it as the character
rises: that is how the player reads the height of a jump.

**Costs.** One ground query and twelve triangles on the main CPU. The first shadow of a
frame makes VU1 finish its queue; drawing all shadows together at the end of the frame
would avoid that.

**How the repository differs.** The catalog says the shadow does not bend at an edge;
`fitted()` does.

## Decals

A mark on a surface (a bullet hole, a footprint, a scorch) without changing the level's
texture.

- **Runs on:** main CPU and the graphics chip; the converter for baked decals.
- **For:** marks left by play, and fixed marks on a level.
- **Our status:** **not built** (searched "decal" in `crates`, `docs`, `tools`: none).
- **Used in:** no sourced example.

**How it works.** Three levels:

1. *A lined-up rectangle.* At the hit point, a small see-through rectangle facing out
   from the surface. A fixed number of slots (say 32); a new mark replaces the oldest.
   Its problem: it lies at the same depth as the surface and the two flicker through
   each other. The cure is to lift it a few millimetres or to use the chip's depth
   settings; which works right on this chip is not verified. At corners and edges the
   rectangle hangs in the air.
2. *A baked decal.* Marks that never change (road lines, writing on walls) are written
   into the level by the converter as small triangles of their own. At run time they
   cost what any triangle costs.
3. *A decal wrapped on the surface.* Find the triangles inside the decal's box, cut them
   to the box and make new triangles. It sits on curved surfaces, but means cutting
   triangles on the CPU for every decal. Not done at run time on this console (see
   [What does not carry over](README.md#what-does-not-carry-over-to-this-hardware)).

## Baked lighting

Work out the light of what never moves once, in Blender, and store it in the corners'
colours (or in a second texture).

- **Runs on:** Blender and the converter; VU1 only draws the colours.
- **For:** light that would cost cycles a triangle at run time, and could not cast
  shadows anyway.
- **Our status:** **partly built.** Baking into vertex colours (an Emission material in
  Blender, `Mesh3d::unlit`) runs on a console at 70 cycles a triangle; three coloured
  lights and a sky and ground ambient for what moves run at 82 *(console)*
  ([Light, shadows and sky](../lighting.md#1-bake-the-levels-light-in-blender)). Light
  maps are not built.
- **Used in:** no sourced example.

**How it works.** Blender works out the level's light once, with shadows, soft edges and
light bouncing off walls, and writes the result into the corners' colours. The console
draws those colours as they are. Only moving things are lit while the game runs.

A *light map* is the finer form: the light goes into a texture of its own, and the
geometry is drawn a second time with it, multiplied. Sharp shadows, whatever the
spacing of the corners; the cost is a second pass and the texture's memory.

## Sky and clouds

A dome or backdrop with a ready-made, seamless cloud texture that slides slowly.

- **Runs on:** the graphics chip; the converter (making cloud textures from noise).
- **For:** a sky that lives, on hardware that cannot draw real clouds.
- **Our status:** **partly built.** `Sky` (`crates/bevy_ps2/src/render3d.rs:1009`), three
  colours that follow the horizon, runs on a console (`dusk`); `SkyPicture`
  (`crates/bevy_ps2/src/render3d/sky_picture.rs`) is built, not run on a console. A dome
  with scrolling clouds and cloud textures made from noise are not built. Guide:
  [Light, shadows and sky](../lighting.md#4-a-sky).
- **Used in:** Jak and Daxter and Ratchet & Clank each have a sky renderer of their own
  ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/renderers.md));
  how they draw clouds is not described.

**Why the modern way does not carry over.** Modern clouds march a ray through the cloud
for every pixel, read a 3D noise texture at each step and work out the light with a
second march towards the sun: dozens of texture reads and exponentials a pixel. The chip
has no program per pixel.

**What carries over** is the noise that gives clouds their shape, worked out once, at
build time, into an ordinary texture ([noise](#noise)). On the console: a dome mesh with
a seamless cloud texture whose coordinates slide slowly; two layers at different speeds
and scales, added together, make clouds seem to change shape; towards the horizon they
fade into the fog colour.

**How the repository differs.** `SkyPicture` is a flat strip of sprites that slides with
the camera, not a dome mesh.

## Noise

Values that are random but change smoothly: for wind, flicker, camera shake, terrain and
clouds.

- **Runs on:** the converter (textures made at build time); the main CPU (a few values a
  frame).
- **For:** anything that should look natural rather than random.
- **Our status:** **partly built.** `Rng` (`crates/bevy_ps2/src/random.rs:25`), a seeded
  xorshift32 that gives the same numbers on every platform
  ([Time, tweens and random numbers](../time.md)). No noise function, and no noise
  textures in the converter (searched noise, perlin, worley: only the audio crate's
  noise sound).
- **Used in:** no sourced example.

**How it works.**

1. *A hash function* mixes one or two integers into a number that looks random; the same
   input always gives the same output.
2. *Value noise:* random values only at whole-number points; in between, blend the four
   neighbours. A straight blend looks blocky; a smooth-step curve fixes it.
3. *Gradient noise (Perlin):* keep a random direction at each grid point instead of a
   value; take the dot product of each corner's direction with the way to the point, and
   blend the four. More natural, dearer.
4. *Cell noise (Worley):* put one randomly moved point in each cell; the value is the
   distance to the nearest point. Organic, cell-like patterns.
5. *Layers (octaves):* add the same noise several times, each at a higher frequency and
   a smaller amplitude, so fine detail rides on large shapes.

**On this console.** Patterns for pictures are baked into textures at build time. The few
values needed while playing (a shake, a flicker, wind per tile) come from an integer
hash and value noise on the CPU: a few multiplications and shifts.

## Bloom

A halo of light that spills from bright parts of the picture.

- **Runs on:** the graphics chip (a few large filled rectangles).
- **For:** the glow around bright lights.
- **Our status:** **not built** (searched "bloom": none).
- **Used in:** Shadow of the Colossus has bloom ("Bloom is the vague glow of the sky",
  its director in a [developer interview](https://glitterberri.com/extended-developer-interview/the-graphic-designers-tell-it-straight-3/));
  how it was made is not said.

**How it works (the old way).**

1. *Threshold:* keep only the bright parts of the picture.
2. *Shrink* to a half, a quarter: each halving leaves a quarter of the pixels.
3. *Blur:* each pixel becomes the average of its neighbours; a box blur done across and
   then down costs twice the radius instead of its square.
4. *Add back* the blurred picture over the real one.

It cannot tell a white object from a glowing one, which is why that era's bloom made
everything glow.

**On this console** *(assessment, not tried)*. The chip can use its own screen buffer as
a texture. Draw the screen into a small buffer (128 × 128, say) as one textured
rectangle: shrinking and filtering come together. Threshold by subtracting a fixed value
with a subtractive rectangle. Blur by drawing the small buffer onto itself a few pixels
off and half see-through. Add the result back over the screen with one additive
full-screen rectangle. All of it is what the chip is good at.

**Costs.** Video memory for the small buffer; a few full-screen passes.

## Light shafts

Visible rays of sun through trees or a window, drawn as flat additive rectangles placed
only at the edges of shadows.

- **Runs on:** the graphics chip (rectangles); the main CPU (rays against the level), or
  the converter for fixed levels.
- **For:** sunbeams.
- **Our status:** **not built** (searched "light shaft", "god ray": none).
- **Used in:** no sourced example (the method comes from a video about a modern game).

**How it works.** Of three known ways, flat rectangles are the one that carries over:

1. Rectangles at chosen places, painted in the sun's colour with a gradient, tilted
   towards the sun, added to the picture.
2. A shaft must not come out of the middle of a tree or open sea, so shafts are drawn
   only at the *edge* of a shadow: test points around each shaft against the sun and
   count how many are lit. Half lit, half in shadow: full shaft; all lit or all dark: no
   shaft.
3. Average each shaft's opacity over about a second, so swaying trees do not make it
   flicker.

**On this console** *(assessment, not tried)*. "Is it in the sun" is a ray from the point
towards the sun against the level's collision. Sixteen rays a shaft each frame is too
dear; one or two a frame, averaged over time, cut the cost as well as the flicker. In a
fixed level the converter can work out the shafts' places and opacities ahead, and the
only cost left is filling the rectangles.

## Multi-pass drawing and water

Draw the same geometry a second time with another texture and blend mode, for shine,
reflection and layers.

- **Runs on:** VU1 (texture coordinates from the normal) and the graphics chip.
- **For:** shiny, reflecting or layered surfaces that one texture cannot make.
- **Our status:** **not built.** `UvScroll` is the only piece of it
  ([scrolling texture coordinates](vu1.md#scrolling-texture-coordinates)).
- **Used in:** Primal's sea: "a real-time rendered parabolic environment map and
  refracted undersea view" ([SIGGRAPH 2003 sketch](https://web.archive.org/web/2012/http://www.technology.scee.net/files/presentations/siggraph2003/PrimalSeasSketches.pdf));
  SWAT used separate passes for lights over the scenery, by its developer's account
  ([Matt Godbolt](https://www.xania.org/201003/swat-ps2-renderer)).

**How it works.** Examples of a second pass:

- *Environment reflection:* the VU1 program makes texture coordinates from each corner's
  normal, and a small picture of the surroundings is added. Car paint, metal, wet floors.
- *Detail texture:* a small, much-repeated texture multiplied over a large one, so it
  does not look blurred up close.
- *Light map:* see [baked lighting](#baked-lighting).

**Water, in layers:** (1) a scrolling texture; (2) corners moved up and down by sine
waves in the VU1 program; (3) a second pass with environment reflection; (4) rings that
spread where something touches the water; (5) splash particles. Real reflection and
refraction are the dear part: they mean drawing the scene again from below the water or
mirrored.

**Costs.** Each pass transforms the triangles again and fills the pixels again.

## 2D: runs of sprites, and text

Sprites that share a texture are sent as one run, with the texture set once.

- **Runs on:** the graphics chip.
- **For:** `draw_2d_micros` high.
- **Our status:** **partly built.** Tile maps and picture-font text are sent as runs of
  sprites (`crates/bevy_ps2/src/tilemap.rs:336`, `crates/bevy_ps2/src/render.rs:706`);
  every ordinary `Sprite` starts a run of its own, so its texture is set again for each
  sprite (`crates/bevy_ps2/src/render.rs:1080`). 502 quads with three systems, input and
  drawing take 2.8 ms *(console)*; the newer 2D work is not run on a console. Counters:
  `draw_2d_micros`, `sprites`, `texts`, `tiles`. Guide: [2D games](../2d.md).
- **Used in:** no sourced example.

**How it works.** A sprite is one rectangle for the chip, and cheap. What costs is
changing a setting, above all the texture. Sprites with the same texture one after the
other need it set once, and go as one run. Text is one sprite a character, all sharing
the font's texture.

**Rules.** Gather sprites into one atlas texture. Make text again only when it changes.
Screen-sized see-through sprites cost filling: a few are fine, layers of them are not.

**How the repository differs.** Consecutive plain sprites with the same texture are not
joined into one run.

## Split screen

Two or more players, each with a rectangle of the screen and a camera of their own.

- **Runs on:** the graphics chip (scissor and origin) and the main CPU (one mesh pass per
  view).
- **For:** games for two players on one console.
- **Our status:** **not built**; the recipe is written
  ([Roadmap](../ROADMAP.md#010x--game-basics), "Split screen";
  [Cameras](../camera.md#10-split-screen-not-yet)).
- **Used in:** no sourced example.

**How it works.** For each player: narrow the chip's drawing area (the scissor) to the
player's rectangle and move the centre; draw the sky and the meshes from that camera.
Clear the depth buffer once for all views. Draw 2D last, over the whole screen.

**Costs.** The mesh pass (collect, cull, queue, wait) runs once per view: two players are
about twice the 3D time *(estimate; not measured)*.
