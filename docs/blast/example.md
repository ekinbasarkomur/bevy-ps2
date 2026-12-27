# A tour of the `blast` example

Every kind of [blast](../blast.md) in one yard, each beside something without it, so
that the difference is on the screen and in numbers. This page reads its code from the
first line. The parts it uses are explained in [Blasts](../blast.md),
[Blasts born of a hit or of a death](born-of-a-hit.md) and
[Kinds of damage](../rules/sides-and-kinds.md#kinds-of-damage-and-resistance).

## The `blast` example

### What it shows

![The yard from above, with four lines of numbers at the top](../images/examples/blast.png)

Nothing in the program measures a distance to decide who is hurt. From left to right:

- **the bomb**: a ball on a fuse among dummies whose near sides are 1, 2, 3, 4, 5 and 7
  metres away. A wall shelters one, and one is the bomb's owner. Where it went off a
  patch burns for two seconds;
- **the blades**: a burning one and a plain one, each with a dummy in its way and others
  near it. One of those near the fire resists fire;
- **the rockets**: one bursts on a dummy, one on a wall;
- **the barrels** (front): three boxes set up by custom properties, which set each other
  off, one frame apart.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc blast --run` |
| In a browser | `./x web blast --run` |
| On a console | `./x ps2 blast --release --run` |
| Its checks | `./x pc blast --test`, `./x web blast --test`, `./x ps2 blast --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| ✕ | Space | A bomb with a fuse of half a second |
| □ | C | Both blades swing |
| ○ | V | Both rockets |
| △ | F | A shot at the first barrel |
| R1 | E | Everything is whole again, the barrels too |

In a test and on a console a script presses them, on frames 30 (the bomb), 90 (the
blades), 150 and 180 (the rockets) and 240 (the shot); the checks run on frame 300, and
the buttons are yours from then on. In the PC's window and on the web page they are
yours from the start; F1 (or "Play by itself" on the page) starts the script.

### Its assets

One level, `assets/levels/LVL_Yard.glb`, written by `make-assets.py` as Blender would
export it: a floor and two walls to see, the same three once more with a
[`ColliderMarker`](../collision.md#the-collidermarker-property) property (what stops a
rocket and shelters from the bomb), and three barrels. What a barrel is, is one line:

From `examples/blast/make-assets.py`:

```python
BARREL = {"Health": 10, "BlastOnDeath": 2.5, "BlastDamage": 30, "BlastKind": 1, "BlastKnock": 4, "BlastMask": 6}
```

Change it and run `python3 examples/blast/make-assets.py`; the build converts the file.
The dummies, blades and rockets are made in code. (`assets/properties.json` is written
by the build: [the list file](../workflow/checks.md).)

### A tour of the source

**The program.** The engine's plugin, the four rules of the
[library](../rules.md) that the yard uses, and two properties the level may use:

From `examples/blast/src/lib.rs`:

```rust
    .add_plugins(Ps2Plugin)
    // The game's rules, each one it uses.
    .add_plugins((
        HealthPlugin,
        ResistancePlugin,
        KnockPlugin,
        BlastOnDeathPlugin,
    ))
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup);
    // What an object of the level is, is said in Blender: these two custom properties
    // become the rules' components of the same names.
    rules::health::properties(&mut app);
    rules::blast::properties(&mut app);
```

and one chain of systems:

From `examples/blast/src/lib.rs`:

```rust
    app.add_systems(Update, (dress, act, burn_fuses, swing, record, hud).chain())
        .add_systems(First, checks);
```

**`setup`** loads the level and puts the dummies in it. All of them are the same bundle;
three get one component more, which is all that makes them different:

From `examples/blast/src/lib.rs`:

```rust
        match name {
            "owner" => owner = dummy,
            // Pushed by what hits it, as the hit says.
            "5 m" => {
                commands.entity(dummy).insert(KnockOnHit::new(1.0));
            }
            // Takes half of fire, and everything else as it comes.
            "fire proof" => {
                commands
                    .entity(dummy)
                    .insert(Resistance::NONE.taking(kind::FIRE, 0.5));
            }
            _ => {}
        }
```

It then makes two arms with a blade and a hit area each. The left one's hit area gets a
`BlastOnHit`; that is quoted under
[a burning blade](born-of-a-hit.md#born-of-a-hit-a-burning-blade).

**`dress`** gives each barrel of the level a collider, when it appears
([a barrel](../rules/pushes-and-deaths.md#bursting-at-a-death-a-barrel)).

**`act`** is the buttons, or the script. Each starts one thing. The bomb is a ball with
a number, and no blast yet:

From `examples/blast/src/lib.rs`:

```rust
    // A bomb: a ball with a fuse. It is no blast yet.
    if on(GamepadButton::South, BOMB_ON) {
        let bomb = commands
            .spawn((
                Fuse(FUSE),
                Mesh3d::new(yard.ball, Color(40, 40, 45)),
                Transform::from_translation(BOMB_AT),
            ))
            .id();
        story.bomb = Some(bomb);
    }
```

**`burn_fuses`** counts that number down and puts the `Blast` on the ball when it is
over ([the smallest working code](../blast.md#the-smallest-working-code)).

**`swing`** turns the arms by a table of angles. The hit areas follow them by
themselves; their windows were started by `act`.

**`record`** reads the five messages (`HitLanded`, `Hurt`, `Died`, `Blasted`,
`BlastHit`). It colours who was hurt, and spawns the burning patch where the bomb went
off ([What a blast sends](../blast.md#what-a-blast-sends)). The rest of it keeps the
messages for the checks, which a game does not need.

**`hud`** writes what each dummy has taken, ten times a second.

### What it checks

26 checks in its source (`./x pc blast --test` runs them and prints each with `ok` or
`FAIL`):

- the bomb took 60, 48, 36, 24 and 12 from the dummies 1 to 5 metres from it
- each blast hit says how far the dummy was and the share it took for that
- the dummy 7 metres away was out of reach: never met, nothing taken
- a wall sheltered the dummy 3 metres away behind it; the other at 3 metres took 36
- the bomb's owner, 2 metres from it, was not hurt; the other at 2 metres took 48
- it was applied once, in the frame the blast was put on it, to five; and its entity was
  gone
- all five were hurt in that one frame
- the dummy 5 metres away was pushed 0.15 metres, straight away from the middle
- the patch the bomb left burned five times, half a second apart, the first at once
- each time it took 3 from the dummy standing in it, and nothing from any other: 75 in all
- and was gone when its two seconds were over
- the burning blade: its 10 and the whole 12 of the fire on the dummy it touched, in one
  frame
- one blast, born at the point of contact (the blade's, in that dummy), for the arm that
  swung
- the dummy near it took the fire by its distance from there: between 4 and 8
- the one that resists fire took half of what its distance gives; the far one nothing
- the plain blade: 10 on the dummy it touched, nothing round it, and no blast
- the rocket that met a dummy: its 8 and the whole 30 of one blast at the point of the hit
- the dummy beside it took 19.19: 30 less what 1.08 metres of 3 takes off
- the rocket that met the wall burst there, its radius off the wall
- and took 21.35 from the dummy by the wall, 0.86 metres from there
- both rockets were despawned where they ended
- three barrels came from the level file with the health and the blast its properties give
- a shot killed the first; each burst the frame after it died, one frame after the other
- the last took 12 from the bystander 1.5 metres from its side; the others did not reach
- altogether 12 blasts: the bomb, its patch five times, one blade, two rockets, three
  barrels
- something was drawn

In groups: the first eight prove [the falloff, the walls and the owner](../blast.md#a-blast-damage-round-a-point)
of one blast applied once; the next three
[the patch](../blast.md#a-blast-that-goes-on-a-burning-patch); the five after them that
the burning blade does what the plain one does and one blast more, and that resistance
halves it; the next five that a rocket bursts once, where it ended, on a dummy and on a
wall; four that the barrels are made by their properties and go up one frame after the
other. "Altogether 12 blasts" proves that nothing went off that should not have.

### Ideas to change

Each was run with `./x pc blast --release --test`. A check that fails after a change is
not a bug: most of them name the numbers of the unchanged yard. The chapter's other
pages have more, part by part.

| Change | What happens |
|---|---|
| `const BOMB`: `Blast::new(6.0, ..)` → `8.0` | Everything further out is hurt and each takes more: 60, 51.4, 42.9, 34.3, 25.7, and the dummy at 7 metres 8.6. It reaches the blades' dummies too. 10 checks fail |
| `const BOMB`: add `.with_falloff(Falloff::None)` | Everything in reach takes the whole 60, and the dummy at 5 metres is thrown 0.75 m. 6 checks fail |
| `.insert(BOMB.owned_by(yard.owner))` → `.insert(BOMB)` | The bomb hurts the one who laid it: 48. 3 checks fail |
| `const FLAME`: `Blast::new(2.5, ..)` → `4.0` | The burning blade reaches the far dummy and one of the plain blade's. 4 checks fail |
| `taking(kind::FIRE, 0.5)` → `2.0` | The resistant dummy is hurt most of the three near the fire: 15.59. 1 check fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 362 |
| [Hit queries: shots and swings](../aim.md#hit-queries-shots-and-swings) | `HitFilter` at `src/lib.rs` line 72 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 222 |
| [A blast: damage round a point](../blast.md#a-blast-damage-round-a-point) | `Blast` at `src/lib.rs` line 78; `Blasted` at line 201; `BlastHit` at line 202; `Falloff` at line 87 |
| [A blast that goes on: a burning patch](../blast.md#a-blast-that-goes-on-a-burning-patch) | `.burning` at `src/lib.rs` line 89 |
| [Born of a hit: a burning blade](born-of-a-hit.md#born-of-a-hit-a-burning-blade) | `BlastOnHit` at `src/lib.rs` line 327 |
| [Born of a hit: a rocket](born-of-a-hit.md#born-of-a-hit-a-rocket) | `BlastOnHit` at `src/lib.rs` line 327; `Projectile` at line 430 |
| [The `Blast`, `BlastOnHit`, `BlastDamage`, `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`, `BlastMask`, `BlastWalls`, `BlastEvery`, `BlastLife` and `BlastSpareHit` properties](born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) | `"BlastDamage"` at `make-assets.py` line 39 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 254 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Yard.glb` |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` at `make-assets.py` line 98 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 275; `.with_layers` at line 275 |
| [Debugging tools](../debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 245 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 390 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 217; `Region` at line 218 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 219 |
| [Who can be hit](../hits.md#who-can-be-hit) | `.owned_by` at `src/lib.rs` line 320 |
| [A hit area on a blade](../hits/hit-areas.md#a-hit-area-on-a-blade) | `Hitbox` at `src/lib.rs` line 318; `.owned_by` at line 320 |
| [On only during the cut](../hits/hit-areas.md#on-only-during-the-cut) | `HitboxWindow` at `src/lib.rs` line 321 |
| [Projectiles](../hits/projectiles.md#projectiles) | `Projectile` at `src/lib.rs` line 430 |
| [Shots that arrive at once](../hits/projectiles.md#shots-that-arrive-at-once) | `Shoot` at `src/lib.rs` line 447 |
| [Walls: which level](../hits/projectiles.md#walls-which-level) | `InLevel` at `src/lib.rs` line 188 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 392; `GamepadButton` at line 405 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 400 |
| [Setup and teardown of one object](../lifecycle/objects.md) | `Added` at `src/lib.rs` line 377 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 276; `Camera3d` at line 352 |
| [Rules are yours: health, damage and death](../rules.md) | `rules::` at `src/lib.rs` line 235 |
| [Health and damage](../rules/health.md#health-and-damage) | `Health` at `src/lib.rs` line 274; `Damage` at line 78; `Hurt` at line 199; `Died` at line 200; `HitLanded` at line 198 |
| [The `Health` and `Invulnerable` properties](../rules/health.md#the-health-and-invulnerable-properties) | `"Health"` at `make-assets.py` line 15 |
| [A push: `KnockOnHit`](../rules/pushes-and-deaths.md#a-push-knockonhit) | `KnockOnHit` at `src/lib.rs` line 284; `.with_knock` at line 78 |
| [Bursting at a death: a barrel](../rules/pushes-and-deaths.md#bursting-at-a-death-a-barrel) | `BlastOnDeath` at `src/lib.rs` line 377 |
| [The `BlastOnDeath` property](../rules/pushes-and-deaths.md#the-blastondeath-property) | `"BlastOnDeath"` at `make-assets.py` line 16 |
| [Kinds of damage, and resistance](../rules/sides-and-kinds.md#kinds-of-damage-and-resistance) | `Resistance` at `src/lib.rs` line 290; `.of_kind` at line 78 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 620 |

- **Engine types:** [`Blast`](../reference.md#blast), [`BlastHit`](../reference.md#blasthit),
  [`BlastOnDeath`](../rules-reference.md#blastondeath), [`BlastOnHit`](../reference.md#blastonhit),
  [`Blasted`](../reference.md#blasted), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collider`](../reference.md#collider), [`Color`](../reference.md#color),
  [`Damage`](../reference.md#damage), [`DebugPlugin`](../reference.md#debugplugin),
  [`Died`](../rules-reference.md#died), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings), [`Falloff`](../reference.md#falloff),
  [`FrameStats`](../reference.md#framestats), [`Health`](../rules-reference.md#health),
  [`HitFilter`](../reference.md#hitfilter), [`HitLanded`](../reference.md#hitlanded),
  [`Hitbox`](../reference.md#hitbox), [`HitboxWindow`](../reference.md#hitboxwindow),
  [`Hurt`](../rules-reference.md#hurt), [`InLevel`](../reference.md#inlevel),
  [`KnockOnHit`](../rules-reference.md#knockonhit), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Projectile`](../reference.md#projectile),
  [`PropertyApp`](../reference.md#propertyapp), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Region`](../reference.md#region), [`Resistance`](../rules-reference.md#resistance),
  [`Scenes`](../reference.md#scenes), [`Shoot`](../reference.md#shoot),
  [`Text`](../reference.md#text). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Its 26 checks passed on a real PlayStation 2 on 27 December 2026 (2,611 KiB of RAM); the
times are in [What a blast costs](../blast.md#what-it-costs). What is still to be looked
at there is in [console-todo/blast.md](../../console-todo/blast.md).

### Files

- `examples/blast/src/lib.rs`: the program
- `examples/blast/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/blast/assets/`: what the game reads by name; `properties.json`; `levels/`:
  `LVL_Yard.glb`

### See also

- [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example),
  [`projectiles`](../hits/projectiles.md#the-projectiles-example) and
  [`reactions`](../hits/reactions.md#the-reactions-example): the contacts and the answers.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.
