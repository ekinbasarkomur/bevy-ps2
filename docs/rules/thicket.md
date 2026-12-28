# A tour of the `thicket` example

A small game whose every rule is the game's own: the engine finds who was touched, and
what a touch means comes from [the library beside it](../rules.md). The guide,
[Rules are yours](../rules.md), builds this game rule by rule and quotes its code on the
way. This page is the game itself: how to play it, how its files fit together, and what
its 29 checks prove.

## The `thicket` example

### What it shows

![The garden from above: a gardener with a hoe by the gate, a beetle, two mosslings, a row of pods, a scarecrow; a red bar at the top](../images/examples/thicket.png)

A gardener with five health clears a walled garden with a hoe and with thrown ember jars.

- **The beetle**'s shell lets a quarter of a blow through, and fire goes through it whole.
- **A mossling** takes fire twice. The one behind the hedge is sheltered from it.
- **Three spore pods** in a row: one blow at the first sets off the row, a frame apart, and
  the gardener who stands too near is hurt once and safe for the next 0.6 seconds.
- **A dewdrop** heals.
- **The scarecrow** is a friend: the hoe passes through it. Its rules are typed in Blender.
- **The deathcap**'s burst kills the gardener, who stands at the gate again a second and a
  half later.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc thicket --run` |
| In a browser | `./x web thicket --run` |
| On a console | `./x ps2 thicket --release --run` |
| Its checks | `./x pc thicket --test`, `./x web thicket --test`, `./x ps2 thicket --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick or d-pad | W A S D | Walk |
| □ | C | Swing the hoe |
| ○ | F | Throw an ember jar |

In a test and on a console a script plays the game through and then the checks look at what
happened. In the PC's window and on the web page the gardener is yours from the start; F1
(or "Play by itself" on the page) runs the script.

### Its assets

One level and five small models, all of boxes, written by `make-assets.py` the way Blender's
exporter writes them, custom properties included. `LVL_Garden.glb` is the garden, 16 metres
by 12: a floor, four walls and a hedge that are drawn and collide, and an empty for each
thing in it, with a `Kind` property ([Kinds](../workflow/kinds.md)). Two objects differ from
their kind:

- `Deathcap` is a `Sporepod` with two [values of its own](../workflow/fields.md), `Burst` = 5 and
  `BurstRadius` = 3;
- `Scarecrow` has a kind without rules and the library's properties beside it:

From `examples/thicket/make-assets.py`:

```python
    "Scarecrow", (-0.2, 0.0, -0.2), (0.2, 1.5, 0.2), (200, 170, 100), at=(-3.0, 0.0, -4.5),
    extras={"Kind": "Scarecrow", "Health": 2.0, "Team": 1, "DespawnOnDeath": 0.5, "KnockOnHit": 1.0, "Resistance": 0.0, "ResistanceKind": 1},
```

`Burrow` is the engine's [`Spawner`](../workflow/spawners.md): three beetles in all, two at a
time. `assets/properties.json` is written by the build, for the add-on.

### A tour of the source

**`src/lib.rs`, the program.** The engine's plugins, then a plugin for each rule the game
uses ([quoted in the guide](../rules.md#the-library-and-adding-a-rule-to-a-game)), then the
kinds:

From `examples/thicket/src/lib.rs`:

```rust
    // The kinds: each brings its fields, its setup and its systems.
    .add_kind::<Gardener>()
    .add_kind::<Gate>()
    .add_kind::<Beetle>()
    .add_kind::<Mossling>()
    .add_kind::<Sporepod>()
    .add_kind::<Dewdrop>()
    .add_kind::<Scarecrow>()
```

**What the game gives names to.** The engine carries bits for layers and numbers for sides
and kinds of damage. The game says once what they are:

From `examples/thicket/src/lib.rs`:

```rust
/// What a collider is, one bit each: the engine carries the bits and gives them no
/// meaning.
pub mod layer {
    pub const GARDENER: u16 = 2;
    pub const PEST: u16 = 4;
    pub const PICKUP: u16 = 8;
}

/// The sides: the numbers in [`Team`].
pub mod side {
    pub const GARDENER: u8 = 1;
    pub const PESTS: u8 = 2;
}
```

**`src/kinds/`, one file a thing.** Each has a component, its fields (what Blender may set)
and a `setup` that puts the engine's components and the rules on it. A beetle's is the
longest:

From `examples/thicket/src/kinds/beetle.rs`:

```rust
        entity.insert((
            Model::prop("Beetle"),
            MoveIntent::default().speeds(speed, speed, speed),
            FaceMovement::default(),
            Collider::sphere(0.35)
                .with_offset(Vec3::Y * 0.3)
                .with_layers(layer::PEST, 0),
            // The rules.
            Health::new(fields.number("Health")),
            Resistance::NONE.taking(kind::PHYSICAL, fields.number("Shell")),
            Team(side::PESTS),
            DespawnOnDeath::after(0.3),
        ));
```

Above the comment is what the engine does for it (draw it, walk it, let it be hit), under it
what the game decided. Its bite is a [hit area](../hits/hit-areas.md) on a child, owned by the
beetle, on for a tenth of a second when it stands near enough.

**`src/kinds/gardener.rs`, what the player does.** `control` in `lib.rs` copies the
controller into two components, `MoveIntent` and `Wish`, and `act` answers the wishes:

From `examples/thicket/src/kinds/gardener.rs`:

```rust
        if swing && let Ok(mut window) = hoes.get_mut(gardener.hoe) {
            // The hit area is on for the next fifth of a second, and hits each thing
            // once in that time.
            window.start();
            gardener.swings += 1;
        }
```

The script writes the same two components, so what the checks look at is the game that you
play. A jar is a `Projectile` with a `BlastOnHit`: see
[what stays the engine's](../rules.md#step-8-what-stays-the-engines-the-blast).

**The rest of `lib.rs`** is the bar at the top (`hud`), the script (a list of steps such as
`Go(-2.0, 1.0)` and `Swing`), `record`, which writes down every message with its frame, and
the checks. Nothing in it lowers a health, removes a dead thing or decides who is a friend.

### What it checks

29 checks in its source (`./x pc thicket --test` runs them and prints each with `ok` or
`FAIL`):

- the garden arrived: a gardener, a gate, a beetle, two mosslings, four pods, a dewdrop, a
  scarecrow
- the gardener: 5 health, 0.6 s without harm after a hurt, back at the gate 1.5 s after
  dying, on side 1
- the beetle: 6 health and a shell that takes a quarter of physical damage and all of fire
- the mosslings: 4 health, and fire twice
- the scarecrow's rules were typed in Blender: 2 health, side 1, pushed by hits, gone 0.5
  s after dying, no fire
- a pod bursts for 2 within 2 metres; the deathcap's own values make it 5 within 3, of
  spores
- the jar struck the beetle: 1 of fire and the embers' 3, both in one frame and whole
  through the shell
- the hoe's 2 was half a point to it, four times: 1.5, 1, 0.5 and nothing left
- six hits landed on it and all six hurt, each by what its HitLanded says once the shell's
  rule has been at it
- it died of the fourth blow, once, and was gone 0.3 s later
- the beetle bit twice, a second apart, 1 each: the gardener had 3
- the mossling in the open took the jar's 1 as 2 and the embers' 3 as 6, and died
- the one behind the hedge was within the embers' 2.5 metres, and the hedge sheltered it:
  nothing landed
- one blow killed the first pod; it burst the frame after it died, the second a frame
  later, the third a frame after that
- each pod was gone in the frame it burst
- the first burst took 2 of spores from the gardener: 1 left
- the second burst landed on the gardener a frame later and did not hurt: the time without
  harm
- the dewdrop gave 2 and was gone: the bar went from a fifth to three fifths
- the hoe passed through the scarecrow, which is on the gardener's side: no hit was sent
- the deathcap's burst took 5 of spores from the gardener, who had 3, and killed it
- and the scarecrow, 2.2 metres from it: spores are no side's, so it died too, and was
  gone 0.5 s later
- the burst said how hard it pushes (3) and which way: away from its middle
- dead, the gardener lay where it fell
- a second and a half after dying it stood at the gate, whole
- the bar showed every step: 0.8, 0.6, 0.2, 0.6, 0 and 1
- the bar is on the screen: its back, and in front of it as much as is filled, all of it
  now
- the burrow made two beetles and waits with the third: two at a time
- in all the engine sent 18 hits; the rules let 17 of them hurt, and 8 things died
- something was drawn

In groups: the first six prove what the kinds, the level file and the scarecrow's properties
gave each thing; the next five the beetle's shell, its death and its bites; then a mossling
that burns and one behind a hedge; the row of pods and the time without harm; the dewdrop; a
friend that the hoe passes through and the burst does not; coming back; the bar, the spawner,
and the count of everything.

### Ideas to change

The guide has [twelve changes](../rules.md#try-changing), a row for each rule. Four more, run
with `./x pc thicket --release --test`:

| Change | What happens |
|---|---|
| `kinds/mossling.rs`: `Field::number("Burns", 2.0)` → `1.0` | The mossling takes 1 and 3, and still dies: it has 4. 2 checks fail, the ones that name the doubled numbers |
| `kinds/gardener.rs`: `EMBERS`, `Blast::new(2.5, ..)` → `1.5` | Nothing changes: the open mossling stands at the middle, and nothing else was reached before either. All 29 checks pass |
| `kinds/gardener.rs`: `Field::number("Health", 5.0)` → `9.0` | The deathcap takes 5 of the 7 that are left: the gardener lives, and nothing comes back. The bar shows 0.89, 0.78, 0.56, 0.78 and 0.22. 10 checks fail |
| `make-assets.py`: the scarecrow's `"Team": 1` → `2`, and the script run again | The hoe hits the friend for 2, and it dies on frame 826. 4 checks fail |

### Uses

- **The rules library's:** [`BlastOnDeath`](../rules-reference.md#blastondeath),
  [`ComeBack`](../rules-reference.md#comeback),
  [`DespawnOnDeath`](../rules-reference.md#despawnondeath),
  [`Died`](../rules-reference.md#died),
  [`HealOnTouch`](../rules-reference.md#healontouch),
  [`Health`](../rules-reference.md#health), [`Hurt`](../rules-reference.md#hurt),
  [`KnockOnHit`](../rules-reference.md#knockonhit),
  [`Resistance`](../rules-reference.md#resistance),
  [`Revived`](../rules-reference.md#revived), [`Team`](../rules-reference.md#team),
  [`TellRevived`](../rules-reference.md#tellrevived).
- **Engine types:** [`Bar`](../reference.md#bar), [`Blast`](../reference.md#blast),
  [`BlastOnHit`](../reference.md#blastonhit), [`Blasted`](../reference.md#blasted),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Collider`](../reference.md#collider),
  [`Color`](../reference.md#color), [`Damage`](../reference.md#damage),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FaceMovement`](../reference.md#facemovement), [`Falloff`](../reference.md#falloff),
  [`Field`](../reference.md#field), [`Fields`](../reference.md#fields),
  [`FrameStats`](../reference.md#framestats), [`HitFilter`](../reference.md#hitfilter),
  [`HitGate`](../reference.md#hitgate), [`HitLanded`](../reference.md#hitlanded),
  [`Hitbox`](../reference.md#hitbox), [`HitboxWindow`](../reference.md#hitboxwindow),
  [`Kind`](../reference.md#kind), [`KindInfo`](../reference.md#kindinfo),
  [`KindOf`](../reference.md#kindof), [`KindShape`](../reference.md#kindshape),
  [`LevelFlowPlugin`](../reference.md#levelflowplugin),
  [`LevelLoaded`](../reference.md#levelloaded), [`Levels`](../reference.md#levels),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`MeshId`](../reference.md#meshid), [`Meshes`](../reference.md#meshes),
  [`Model`](../reference.md#model), [`MoveIntent`](../reference.md#moveintent),
  [`Projectile`](../reference.md#projectile),
  [`PropertyApp`](../reference.md#propertyapp), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Region`](../reference.md#region),
  [`Spawner`](../reference.md#spawner), [`Text`](../reference.md#text),
  [`UiPlugin`](../reference.md#uiplugin), [`Unit`](../reference.md#unit). Crates:
  `ps2-rt`, `bevy_ps2`, `rules`.

### Console status

Passed on a console on 28 December 2026: 29 of 29 checks. Its program takes 3,221 KiB of the
4,096 there are ([What it costs](../rules.md#what-it-costs)). What to look at there is in
[console-todo/rules.md](../../console-todo/rules.md).

### Files

- `examples/thicket/src/lib.rs`: the program, the script and the checks
- `examples/thicket/src/kinds/`: a file for each kind
- `examples/thicket/tests/guide.rs`: the code of the guide that is not in the game
- `examples/thicket/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/thicket/assets/`: `levels/LVL_Garden.glb`, five `props/PROP_*.glb`, and
  `properties.json`
- `crates/rules/src/`: the rules, each a file

### See also

- [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example), [`blast`](../blast/example.md) and
  [`reactions`](../hits/reactions.md#the-reactions-example): the contacts, one at a time.
- [`workflow`](../workflow/example.md): kinds, fields and spawners.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.
