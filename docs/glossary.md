# Glossary

The words this book uses for the console's hardware, drawing, collision, animation and
memory, each in one line, with the page that explains it.

**Status:** covers the words of [Optimising for the console](optimise/README.md) and the
pages it links to. A word missing here is likely explained where it is first used.

## Hardware

| Term | Meaning | Explained in |
|---|---|---|
| Emotion Engine (EE), main CPU | The processor that runs the game's code, physics and animation | [The PlayStation 2, explained](ps2-explained.md) |
| VU1 (vector unit 1) | A small processor that transforms every corner and sends triangles to the graphics chip | [Vector unit 1](optimise/vu1.md) |
| VU0 (vector unit 0) | A vector processor tied to the main CPU; the engine uses it for matrix maths | [Vector maths on VU0](vu0.md) |
| Macro mode, micro mode | The two ways to use VU0: single instructions inside the CPU's code, or a small program of its own | [Vector unit 0](optimise/vu0.md#vu0-and-its-two-modes) |
| Graphics Synthesizer (GS), graphics chip | The chip that paints triangles pixel by pixel; it has settings, not programs | [The graphics chip](optimise/gs.md) |
| DMA, VIF | The data path that carries data from main memory to the vector units | [Vector unit 1](optimise/vu1.md#the-path-of-a-mesh) |
| Cache | A small, fast copy of memory inside the processor | [The PlayStation 2, explained](ps2-explained.md#caches-and-the-scratchpad) |
| Instruction cache, data cache | The two caches of the main CPU: 16 KB for code, 8 KB for data | [The PlayStation 2, explained](ps2-explained.md#caches-and-the-scratchpad) |
| Cache miss, cache hit | What was looked for is not in the cache (the CPU goes to main memory and waits), or is | [The main CPU](optimise/cpu-and-memory.md#what-a-cache-miss-is) |
| Scratchpad | 16 KB of fast memory inside the main CPU that the program fills itself | [The main CPU](optimise/cpu-and-memory.md#the-scratchpad) |
| Quadword | 16 bytes: the unit the vector units' memory is counted in | [Vector maths on VU0](vu0.md#why-vec3-and-vec3a-matter) |
| Video memory (VRAM) | The graphics chip's 4 MB: screen buffers and textures | [Memory budgets](performance.md#memory-budgets) |
| Frame buffer | The memory that holds the picture being drawn | [The graphics chip](optimise/gs.md#a-narrow-frame-buffer-half-height-buffers) |
| Depth buffer (Z-buffer) | The memory that holds each pixel's distance from the camera | [The graphics chip](optimise/gs.md#what-the-gs-does-and-cannot-do) |
| Stack | The memory of function calls; 128 KiB here | [Memory budgets](performance.md#memory-budgets) |
| Heap | The memory a game allocates while it runs; 26 MiB here | [Memory budgets](performance.md#memory-budgets) |
| Thread | A second flow of work running beside the first in the same program | [Memory and loading](optimise/memory-and-loading.md#a-reader-thread) |

## Drawing

| Term | Meaning | Explained in |
|---|---|---|
| Vertex, corner | One of a triangle's three points: position, normal, texture point and colour | [Vector unit 1](optimise/vu1.md#vu1-program-and-batches) |
| Vertex program (VU1 microprogram) | The small program that works on every corner | [Architecture](ARCHITECTURE.md#the-vector-unit-vu1) |
| Texture | A picture laid over a surface | [Assets and file names](assets.md) |
| UV, texture coordinates | Where a corner falls in its texture | [Textures that move](effects/moving-textures.md#textures-that-move) |
| Normal | The direction a surface faces; used for light | [Light, shadows and sky](lighting.md) |
| Batch | A group of triangles sent to the vector unit at once; at most 110 here | [Vector unit 1](optimise/vu1.md#vu1-program-and-batches) |
| Fill rate, overdraw | The graphics chip's painting of pixels; painting the same pixel more than once | [The graphics chip](optimise/gs.md#fewer-see-through-surfaces-and-a-particle-budget) |
| View frustum | The cut-off pyramid the camera sees | [Vector unit 1](optimise/vu1.md#frustum-culling) |
| Frustum culling | Not sending a mesh the camera cannot see | [Vector unit 1](optimise/vu1.md#frustum-culling) |
| Clipping | Cutting a triangle that crosses the screen's edge or the near distance | [Vector unit 1](optimise/vu1.md#clipping-and-the-guard-band) |
| Guard band | The wide margin around the screen inside which no cutting is needed | [Vector unit 1](optimise/vu1.md#clipping-and-the-guard-band) |
| Near plane, far plane | The distances where the camera starts and stops drawing | [Cameras](camera.md) |
| Triangle strip | A run where each new corner makes a triangle with the two before it | [Vector unit 1](optimise/vu1.md#triangle-strips) |
| Level of detail (LOD) | A version with fewer triangles for a far object | [Levels of detail](lod.md#level-of-detail-by-distance) |
| Impostor, billboard | A picture on a rectangle facing the camera, in place of an object | [Billboards, copies and hiding](models/billboards-and-copies.md#billboards) |
| Instancing | Drawing one mesh in many places without copying its data | [Vector unit 1](optimise/vu1.md#instancing) |
| Double buffering (in a vector unit) | Splitting its memory in two, filling one half while the other is worked on | [Vector unit 1](optimise/vu1.md#double-buffering-in-vu1-memory) |
| Early kick | Starting the drawing and going on to the next frame's work without waiting | [Vector unit 1](optimise/vu1.md#early-kick) |
| Palette (CLUT) | A texture's table of colours; each pixel keeps a number into it | [The graphics chip](optimise/gs.md#palette-textures-8-bit-and-4-bit) |
| Mipmap | Smaller copies of a texture, made ahead of time | [The graphics chip](optimise/gs.md#mipmaps-and-bilinear-filtering) |
| Bilinear filtering | Mixing the four nearest texture pixels when reading a texture | [The graphics chip](optimise/gs.md#mipmaps-and-bilinear-filtering) |
| See-through (alpha-blended, transparent) | A surface drawn mixed with what is behind it | [Fog, glows and moving textures](effects.md) |
| Blend mode | How a pixel joins the colour behind it | [Blend modes: glow and shade](effects/blend-modes.md#blend-modes-glow-and-shade) |
| Additive, subtractive | Blending that adds the colour to what is behind, or takes it away | [The graphics chip](optimise/gs.md#blend-modes) |
| Fog | Colour turning towards one colour with distance | [Fog by distance](effects/fog.md#fog-by-distance) |
| Decal | A mark stuck on a surface: a bullet hole, a footprint | [The graphics chip](optimise/gs.md#decals) |
| Blob shadow | A dark round shape under a character | [Light, shadows and sky](lighting/shadows-and-sky.md#blob-shadows) |
| Baking | Working something out ahead of time and keeping the result in the data | [Light, shadows and sky](lighting.md#baked-light) |
| Baked lighting, light map | Light worked out ahead and kept in the corners' colours, or in a texture | [The graphics chip](optimise/gs.md#baked-lighting) |
| Multi-pass rendering | Drawing the same geometry again with another texture and mode | [The graphics chip](optimise/gs.md#multi-pass-drawing-and-water) |
| Bloom | A halo spilling from bright parts of the picture | [The graphics chip](optimise/gs.md#bloom) |
| Light shaft (god ray) | A visible ray of sun | [The graphics chip](optimise/gs.md#light-shafts) |
| Noise | Values that are random but change smoothly | [The graphics chip](optimise/gs.md#noise) |
| Particle | A small rectangle of an effect such as smoke or sparks | [Particles](particles.md#emitters) |

## Collision and physics

| Term | Meaning | Explained in |
|---|---|---|
| Ray, raycast | A line from a point in a direction; what does it hit first | [Collision](collision.md#rays) |
| Sweep (shape cast) | Sliding a shape along a path to find where it first touches | [Collision and queries](optimise/collision.md#sphere-and-capsule-sweep) |
| Grid | A search structure that cuts the world into equal squares | [Collision and queries](optimise/collision.md#grid-for-level-collision) |
| Cell | One square of a grid | [What collision costs, and its limits](collision/costs.md#what-collision-costs-and-its-limits) |
| Bounding volume hierarchy (BVH) | A search structure of boxes inside boxes | [Collision and queries](optimise/collision.md#quantised-bounding-volume-tree) |
| Quantise | Keep a number in fewer bits | [Vector unit 1](optimise/vu1.md#smaller-vertex-data) |
| Height field | Ground kept as a grid of heights | [Collision and queries](optimise/collision.md#height-map) |
| Internal edge | The shared edge of two triangles on a flat surface; can make things catch | [Collision and queries](optimise/collision.md#internal-edge-fix) |
| Character controller | Code that moves the player by hand, outside physics | [A character that walks and jumps](characters.md#the-character-controller) |
| Trigger volume | A space that stops nothing and reports what enters | [Colliders, layers and trigger zones](collision/colliders-and-triggers.md#trigger-zones) |
| Layer, mask | Bits that choose what collides with what | [Colliders, layers and trigger zones](collision/colliders-and-triggers.md#colliders-and-layers) |
| Contact | A point where two bodies touch | [The physics trial](physics-trial.md) |
| Solver | The loop that makes contacts keep their rules | [Physics](optimise/physics.md#sequential-impulses-how-the-solver-works) |
| Iteration | One pass of the solver over all contacts | [The physics trial](physics-trial.md) |
| Impulse | A sudden push the solver gives a body | [The physics trial](physics-trial.md) |
| Sequential impulses | A solver that fixes contacts one by one, again and again | [Physics](optimise/physics.md#sequential-impulses-how-the-solver-works) |
| Warm starting | Starting the solver from last frame's answer | [Physics](optimise/physics.md#sequential-impulses-how-the-solver-works) |
| Sleeping | Taking a body that has stopped out of the simulation | [Physics](optimise/physics.md#sleeping) |
| Island | A group of bodies touching each other; they sleep and wake together | [Physics](optimise/physics.md#sleeping) |
| Rolling friction | A rule that slows a rolling body's turning | [Physics](optimise/physics.md#rolling-friction) |
| Joint, constraint | A rule that ties two bodies together | [The physics trial](physics-trial.md) |
| Fixed timestep | Physics always stepping by the same time | [The main CPU](optimise/cpu-and-memory.md#fixed-timestep) |
| Critically damped spring | A spring that reaches its target fastest without overshooting | [Physics](optimise/physics.md#critically-damped-spring) |

## Animation

| Term | Meaning | Explained in |
|---|---|---|
| Bone | One piece of a character's skeleton | [Bones, skins and the `puppet` example](animation/bones.md#in-blender-an-armature) |
| Skinning | Moving a mesh's corners with its bones | [Animation and characters](optimise/animation.md#skinning-and-moving-it-off-the-cpu) |
| Inverse kinematics (IK) | Finding where the elbow or knee must be from where the hand or foot must go | [Animation and characters](optimise/animation.md#two-bone-inverse-kinematics) |
| Animation blending | Joining two poses by a weight | [Mixing animations, events and things held in a hand](animation/mixing-and-events.md#mixing-and-cross-fading-animations) |
| Keyframe | A moment where an animation's pose is stored | [Animation](animation.md#in-blender-tracks-become-animations) |

## Memory and loading

| Term | Meaning | Explained in |
|---|---|---|
| Tile (chunk) | A fixed-size piece of a level | [Memory and loading](optimise/memory-and-loading.md#a-level-in-tiles) |
| Streaming | Loading the part being approached while the game goes on | [Memory and loading](optimise/memory-and-loading.md#streaming-the-world) |
| Reader thread | A thread that does the file reading apart from the game's flow | [Memory and loading](optimise/memory-and-loading.md#a-reader-thread) |
| Pool | Equal slots set aside up front | [Memory and loading](optimise/memory-and-loading.md#fixed-pools) |
| Mark | "Give back everything loaded after this point" | [Levels and loading](levels.md#the-rule-what-is-unloaded) |
| Program chaining | Splitting a game into separate programs that load each other | [Program size](optimise/program-size.md#program-chaining-and-code-overlays) |
| Code overlay | Swapping a piece of code in memory for another | [Program size](optimise/program-size.md#program-chaining-and-code-overlays) |
| Converter (asset pipeline) | The tools that turn Blender's output into files the console reads | [From Blender to the PS2](BLENDER.md) |
| Hot path, hot loop | Code that runs many times every frame | [The main CPU](optimise/cpu-and-memory.md#keeping-the-hot-path-small) |
| Budget | The time or memory set aside for a job | [Performance](performance.md) |
