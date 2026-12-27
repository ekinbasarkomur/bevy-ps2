# Animation and characters

Part of [the optimisation catalog](README.md). Bending a boned mesh, building a character
that needs no bending, putting hands and feet where the world says, mixing poses, and
doing less for characters far away. The work runs on the main CPU (EE), with the
matrix sums of bending on the vector unit VU0; moving it to VU1 is the next step.

**Status:** of the 5 techniques here, 1 is built and run on a console (characters made
of rigid parts), 2 are partly built (skinning, with its matrix work on VU0 measured on a
console; mixing two animations), 1 is built but not run on a console (two-bone inverse
kinematics, 0.12.0 work) and 1 is not built (updating far characters less often). The guides for what exists are
[Models, materials and copies](../models.md) and [Vector maths on VU0](../vu0.md).

**Where the numbers come from.** The VU0 skinning figures were **measured on a console**
([Vector maths on VU0](../vu0.md#results-on-the-console)). The VU1 skinning figures are a
calculation, nothing built. "Used in" names only what a source was read for; the sources
are [at the end of the page](#sources).

---

### Skinning, and moving it off the CPU

Bending a boned mesh: every corner follows the bones it is tied to. What it costs, and
the order in which to make it cheaper.

| | |
|---|---|
| Runs on | main CPU, with the matrix sums on VU0 (macro mode); later VU1 |
| Our status | **partly built**: bent once per position, two bones a corner, bone sums on VU0 (run on a console); no skinning counter, nothing on VU1, every skinned mesh bent every frame whether seen or not |
| Evidence | [`skin.rs`](../../crates/bevy_ps2/src/skin.rs) (one bend per position, not per corner: changelog 0.10.0); two bones a corner ([Mixing animations, events and things held in a hand](../animation/mixing-and-events.md#mixing-and-cross-fading-animations), "Two bones per corner still"); `ps2_rt::vu0::skin_point_normal` ([`vu0.rs`](../../crates/ps2-rt/src/vu0.rs)), measured on a console: `puppet` 3,970 → 3,434 µs a frame ([Vector maths on VU0](../vu0.md#results-on-the-console), changelog 0.11.0) |
| Reach for it | "animation and hierarchy are expensive": `late_micros`. There is no counter for skinning alone; compare a run with and without the character |

**How it works.** Each corner is tied to one or a few bones, with weights. Its new place:
multiply the corner by each of its bones' matrices and add the results by their weights.
The same for its normal. A corner on four bones is four matrix products and a weighted
sum.

```text
 corner c, bones A (0.7) and B (0.3):
   c' = 0.7 · (A · c) + 0.3 · (B · c)
```

**In order, what to do about it:**

1. *Measure.* Run the same scene with and without the character and compare
   `late_micros`, or give the engine a counter of its own for skinning (it has none).
2. *Fewer corners.* A mesh's corners multiply at hard edges (each face wants its own
   normal) and at texture seams. A character of 876 triangles with 2,268 corners (the
   first game's hero, by that game's own count, not rechecked here) has several times
   what it needs: a smooth, well-made mesh has about half as many corners as
   triangles. Smooth shading and fewer seams in Blender bring the number down with no
   code.
3. *Fewer bones a corner.* Two instead of four halves the work.
4. *Use VU0 in macro mode.* The loop stays on the main CPU, but the matrix products and
   the weighted sum are done four numbers at a time.
5. *Move it to VU1.* Load the bone matrices into VU1's memory and let its vertex program
   bend each corner as it transforms it. It leaves the main CPU entirely. The cost,
   calculated, not built: 13 bones take 52 quadwords of VU1 memory, and a batch drops
   from 110 to 104 triangles; and it needs a new kind of VU1 program.

**Where the repository is.** Steps 3 and 4 are done, and step 4 is measured on a
console: on VU0 the two-bone sum of 64 corners takes 13,278 cycles against 65,175 on
the FPU, and `puppet`'s frame is 12.8 % less work. Bending is once per position, not
per triangle corner. Steps 1 and 5 are not done. And every skinned mesh is bent every
frame, in view or not ([`skin.rs`](../../crates/bevy_ps2/src/skin.rs)).

**Used in:** Sony's 2003 talk lists skinning first among jobs for VU0 ("Can be used for
skinning, testing visibility, physics, particles", [Sony 2003](#sources)). Jak and
Daxter sets up "the scratchpad and VU0 for bone work" ([OpenGOAL](#sources)). On today's
machines skinning runs on the graphics processor: SimonDev's optimisation video, about
a study of Doom Eternal's frames, says "you've got your GPU skinning"
([SimonDev, optimisation](#sources); the study itself was not read).

### Character made of rigid parts

Build the character from separate stiff pieces, each riding on one bone, so that nothing
is bent.

| | |
|---|---|
| Runs on | main CPU (moving the parts), VU1 (drawing them as ordinary meshes) |
| Our status | **built, run on a console** |
| Evidence | object animation through `AnimationPlayer` (0.9.0, `examples/scene` verified on a console, changelog 0.9.0); the advice in [Performance: 3D](../performance.md#3d) ("a character made of rigid parts animated as objects costs no bending"); [`BoneAttachment`](../animation/mixing-and-events.md#things-attached-to-bones) (0.11.0, not run on a console). There is no example of a rigid-part character as such |
| Reach for it | skinning is too dear (`late_micros`); counters `late_micros` and `vu1_meshes` (one fixed cost a part) |

**How it works.** Instead of one bent mesh, the character is separate pieces: upper arm,
forearm, body, shin. Each is a child of one bone and moves with it, unbent. Each piece
is an ordinary mesh, drawn straight on VU1.

```text
   ( head )          each box is its own mesh,
   [ body ]          a child of one bone:
  [a]    [a]         no corner is ever bent
   [l]  [l]
```

**Pros:** no bending cost at all. **Cons:** at the joints the pieces show a gap or go
into each other; one mesh a piece, each with its fixed cost. Good for robots, armoured
characters and toy-like characters.

### Two-bone inverse kinematics

Put a hand on a handhold or a foot on sloping ground by working out where the elbow or
knee must be, without any inverse cosine.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | `two_bone_ik` and `FootIk` ([`ik.rs`](../../crates/bevy_ps2/src/ik.rs)), without `acos`; `examples/feet`; [Feet on the ground, hands on points](../ik.md); changelog, Unreleased |
| Reach for it | a hand that must touch a grip, feet that float above or sink into a slope; no counter |

**How it works.** An arm is two bones (upper arm `a`, forearm `b`) and three points:
shoulder, elbow, wrist. The shoulder's place is known, and where the wrist must go (the
target). Only the elbow is to be found. Shoulder, elbow and target make a triangle whose
three sides are known: `a`, `b`, and `d`, the distance from shoulder to target.

```text
              elbow
              ●
         a  / | h  \  b
           /  |      \
 shoulder ●───┴───────● target
          └─ p ─┘
          └──────── d ─────┘
```

Without any angle:

1. Clamp `d`: if it is more than `a + b` the target is out of reach, so bring it a
   little under `a + b`; if it is less than `|a − b|`, a little over.
2. How far along the shoulder–target line the elbow sits:
   `p = (a² − b² + d²) / (2d)`.
3. How far the elbow is off that line: `h = √(a² − p²)`.
4. Which way the elbow points is given by a "pole" direction (elbows back, knees
   forward). Take the part of it at right angles to the shoulder–target line and make
   it one unit long.
5. Elbow = shoulder + (unit direction to target) × `p` + (the pole's unit direction) × `h`.
6. The upper arm turns to "look from shoulder to elbow", the forearm "from elbow to
   target".

In all: two square roots and a few multiplications. No inverse cosine, which the
runtime does not have anyway.

**Foot placement.** Cast a ray down from each foot; the hit is that foot's target. Lower
the hips to the lower of the two feet (or the higher leg is stretched too far), then
solve both legs as above. Smooth the hips' height with a
[critically damped spring](physics.md#critically-damped-spring). The rays can be cast
every other frame ([spreading work over frames](cpu-and-memory.md#spreading-work-over-frames)).

**A known obstacle in the engine.** The animation runs in the engine's own step, after
`Update` and before transforms are passed down, and that step's system set is not
public. So a game's inverse-kinematics system in `Update` is overwritten by the animation
in the same frame, unless the bone it moves is not animated. A place for the game to
write bones after the animation is part of building this.

### Animation blending

Mix two poses bone by bone, so that walking turns into running without a jump, and a
pose made by code can join an animation.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **partly built**: a cross-fade and a held blend of two animations; layers on masks of bones, override or additive (not run on a console) |
| Evidence | `AnimationBlend` ([`animation.rs`](../../crates/bevy_ps2/src/animation.rs)); `AnimationLayers` and `BoneMask` ([`layers.rs`](../../crates/bevy_ps2/src/layers.rs), `examples/layers`, 0.13.0 work); [Mixing animations: mixing two animations](../animation/mixing-and-events.md#mixing-and-cross-fading-animations); not run on a console ([the roadmap](../ROADMAP.md)) |
| Reach for it | a pose that jumps in one frame when the animation changes; a pose made by code (climbing) that cannot be mixed with an animation; the cost is inside `late_micros` |

**How it works.** Two poses are mixed bone by bone: positions along a straight line,
rotations by the shorter way between two quaternions. In a change the weight goes from 0
to 1 over a short time (0.15 to 0.3 s). Give a weight per bone, and the legs can walk
while the arms go to another pose.

**Cost:** for a character of 13 bones, next to nothing: one quaternion blend a bone.

**What exists and what is missing.** `AnimationBlend` does the cross-fade and the held
blend, positions along a line and rotations the shorter way, and can keep the two in
step (`in_step`). `AnimationLayers` puts up to eight more animations over that, each on
a `BoneMask` (a bone and what is under it, or a list), in place of the pose under it or
added to it, with its own time, speed and eased weight: the upper body on another pose.
`AnimateByState<S>` starts the fades and the layers from a state component of the
game's own, so no game code calls either (`anim_states.rs`, `examples/states`).
Missing: mixing a pose given by code with an animation (the IK components write after
the animation instead), and weights between 0 and 1 for single bones of a mask.

### Updating far characters less often; fewer animation keys

Do less animation for characters that are small on screen or not seen, and store fewer
keys.

| | |
|---|---|
| Runs on | main CPU; the converter for the keys |
| Our status | **partly built, not run on a console** |
| Evidence | out of the draw distance a skinned mesh is not bent, if asked for (`DrawDistance::resting_skins`, [`draw_distance.rs`](../../crates/bevy_ps2/src/draw_distance.rs), [Draw distance](../draw-distance.md#7-figures-with-bones)); inside it there is no rate by distance (searched `stagger`): skinned meshes are bent every frame in or out of view ([`skin.rs`](../../crates/bevy_ps2/src/skin.rs)); level of detail is not for boned meshes ([the roadmap](../ROADMAP.md), [More for models: level of detail](../models.md#2-level-of-detail)); `tools/gltf2scene.py` reduces no keys (searched `reduce`, `simplif`, `tolerance`: only palette reduction) |
| Reach for it | "many characters": `late_micros`; there is no counter per character |

**How it works.**

- Update a far character's animation and bending every second or third frame (see
  [spreading work over frames](cpu-and-memory.md#spreading-work-over-frames)); on a
  character a few pixels tall the difference does not show.
- Do not update a character out of view at all.
- In the converter, drop every key that a straight line between its neighbours gives
  back closely enough.

```text
 keys:   ●     ●     ●     ●          the middle two lie on the line
          \___________________        between the first and the last:
 kept:   ●                 ●          drop them
```

---

## Sources

All read on 2026-12-19.

- **Sony 2003**: SCEE Technology Group (Lionel Lemarié), "Reaching for the Limits of PS2
  Performance – How Far Have We Got?", slides, 2003 (slide 29, "VU0 Usage").
  <https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf>
- **OpenGOAL**: the Jak and Daxter decompilation's source documents, foreground
  graphics ("Initialize the scratchpad and VU0 for bone work").
  <https://opengoal.dev/docs/source-docs/jak1/packages/engine/gfx/foreground/>
- **SimonDev, optimisation**: "Most Optimization Advice Misses the REAL Problem" (video;
  quotes from its automatic captions). <https://www.youtube.com/watch?v=phbaxNPJxss>
