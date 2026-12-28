# `gleamway`

Category: [Examples](README.md) › Small complete games

## What it shows

**Gleamway** is a whole small game, from its title screen to its end. In the hamlet
five glints lie about; four of them open the gate in the wall. Behind the gate a plate
leads on to the pond, where stepping stones cross the water to a humming beacon.

It is here to show the engine's parts working *together* in one program of about 2,600
lines: a title menu, options that are kept, a save with CONTINUE, a fade and a loading
screen between two levels, a character on a camera that stays out of walls, things to
collect, a gate that opens with a camera of its own watching, a HUD, a pause menu, a
text box, sound effects, sounds that belong to places, and music that crossfades. Each
of these is one feature of the book, used in the plain way its chapter teaches. This
page is the tour; [A whole small game](../showcase.md) is the same game as a short list
by feature.

It also plays itself: a script presses the buttons through the whole game, and 33
checks watch.

## Picture

![The title screen: GLEAMWAY in large gold letters on dark blue, under it NEW GAME, CONTINUE and OPTIONS, and a line about the save at the bottom](../images/examples/gleamway.png)
*The title screen: a `Menu` with three buttons. The line at the bottom is read from the
save slot.*

![The hamlet seen from behind the character: a golden glint on the lawn to the left, the hut, a stone wall across the back with a wooden gate, the windmill, GLINTS 0/5 in the top left corner and THE HAMLET in the top right](../images/examples/gleamway-hamlet.png)
*The hamlet. The lawn, the hut and the windmill are the level's file; the wall, the
gate and the golden glints were put there by the game's code. The panel in the corner
is the HUD.*

![The wall seen from one side: the gate is a low strip in its gap, almost gone into the ground; the character and a last glint at the left, GLINTS 4/5 in the corner](../images/examples/gleamway-gate.png)
*The fourth glint is taken: the gate sinks, and for a second and a half the view is
that of a second camera that stands by the gate.*

![The character walking through the gap in the stone wall where the gate was, GLINTS 5/5 in the corner, a plate on the ground beyond](../images/examples/gleamway-through-gate.png)
*Through the open gate. Beyond it lies the plate that leads to the pond.*

![A panel headed OPTIONS over the picture of the pond, with three sliders, MUSIC at 0, EFFECTS at 10 and VOICE at 10, and BACK](../images/examples/gleamway-options.png)
*The options, opened from the pause menu: the game stands still behind the panel.*

![The pond: the character in the air between two stepping stones over blue water, GLINTS 2/5 in the corner and THE POND in the top right](../images/examples/gleamway-pond.png)
*The pond, the second level: its stones and gems come from the level's file.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gleamway --run` |
| In a browser | `./x web gleamway --run` |
| On a console | `./x ps2 gleamway --release --run` |
| Its checks | `./x pc gleamway --test`, `./x web gleamway --test`, `./x ps2 gleamway --release --test` |

## Controls

| What | Controller | Keyboard and mouse (the PC's window and the web page) |
|---|---|---|
| Walk | left stick, or the d-pad | W A S D, or the arrow keys |
| Jump | ✕ | Space |
| Swing the camera | right stick, or L1 and R1 | the mouse, or Q and E |
| Pause | START | Enter |
| In menus | d-pad to move, ✕ to choose, △ or ○ to go back; left and right move a slider | arrows, Space, F or V |
| In a text box | ✕ shows the rest of the page, then turns it | Space |

The keys are the engine's fixed layout
([Keyboard and mouse](../input.md#keyboard-and-mouse)); the game binds only controller
buttons.

**Who plays.** On the title screen the game decides once who holds the controller
(`demo::attract`):

- In the PC's window and on the web page the game is yours from the first frame. F1
  (or "Play by itself" on the page) starts it again with the script.
- In a test (`--test`) no controller is found, and after 50 frames the script takes
  over and plays the whole game.
- On a console the same rule holds: with a controller in port 1 the game is yours;
  with none, the script plays.

## Its assets

Fifteen files in `examples/gleamway/assets/`. None of them was made for this game in
Blender: the models are copies of two other examples' exports, and the rest is written
by a script.

| Files | From | What it is |
|---|---|---|
| `levels/LVL_Hamlet.glb`, `collision/COL_Hamlet.glb` | `examples/scene` (`art/Hamlet.blend`) | The first level and what stops you in it |
| `props/PROP_Lantern.glb`, `props/PROP_Flag.glb` | `examples/scene` | The props the hamlet's `PropSpawn` objects ask for |
| `characters/CH_Walker.glb` | `examples/scene` | The character, with "Idle" and "Walk" |
| `levels/LVL_Pond.glb`, `collision/COL_Pond.glb` | `examples/hopper` (`art/Pond.blend`) | The second level: a bank, four stepping stones, an isle with a beacon, water |
| `props/PROP_Gem.glb` | `examples/hopper` | The pond's glints: a gem of 8 triangles that turns |
| `wall.png`, `gate.png`, `hum.png`, `pad.png` | `make-art.py` | Four textures of 32 by 32 pixels, for the things the game builds in code |
| `panel.png` | `make-art.py` | 16 by 16 pixels: the frame of the HUD, the menus' panels and the text box |
| `hamlet.wav`, `pond.wav` | `make-art.py` | The two tunes, 4 and 4.8 seconds long, played in a loop |

The copies are byte for byte the other examples' files. To change a level, open the
`.blend` of the example it came from, export, and copy the `.glb` here.

### What the game reads from the Blender files

How these files are made in Blender is told on the page of
[`scene`](scene.md#its-assets). What matters here is what this game takes from them:

```text
LVL_Hamlet   Start         SpawnPoint = true                 where the character arrives
             Hub           Rotate = 0.8                      the windmill turns (engine)
             Lantern.…     PropSpawn = "Lantern"             two lanterns, a flag (engine)
             PondEdge      ColliderMarker = true             unseen block round the pond (engine)

LVL_Pond     Start         SpawnPoint = true                 where the character arrives
             Gem.1 … Gem.5 PropSpawn = "Gem", Pickup = 1 … 5  the game makes each a glint
             Goal          Goal = 1                         where the game puts the way on
             Vane          Rotate = 1.6                      a vane turns (engine)
PROP_Gem     Gem           Rotate = 2.6                      every gem turns (engine)
```

Three of the names are read by the game's code:

- `Start` through `Scenes::spawn_point(level, "Start")`
  ([Spawn points](../levels/placing.md#spawn-points));
- `Pickup` and `Goal` as properties the engine does not know. The game registers them, and
  every object that has one gets a component of the same name
  ([Properties that become components](../blender-properties.md#properties-that-become-components)).

From `examples/gleamway/src/lib.rs`, lines 323-325:

```rust
        // What the pond's file marks with a property is a component of this game.
        .property::<world::Pickup>("Pickup")
        .property::<world::Goal>("Goal")
```

So the two levels show the two ways of putting things into a level. The hamlet's
glints are places written in the code (`GLINTS` in `world.rs`); the pond's are objects
of the level, and moving one in Blender moves it in the game.

### What the script writes

`make-art.py` uses nothing but Python's own library, and every number in it is fixed,
so the files come out the same each time. A picture is a function from a pixel to a
colour:

From `examples/gleamway/make-art.py`, lines 56-64:

```python
def wall(x, y):
    # Courses of stone 8 texels high, every other one shifted by half a stone.
    course = y // 8
    along = (x + (8 if course % 2 else 0)) % 32
    stone = (along // 16, course)
    if y % 8 == 0 or along % 16 == 0:
        return shade((70, 66, 74), 0.9 + 0.2 * noise(x, y, 1))
    tone = 0.8 + 0.3 * noise(stone[0], stone[1], 2) + 0.1 * noise(x, y, 3)
    return shade((150, 144, 132), tone)
```

A dark line where a row of stones or a stone begins, and elsewhere a grey that differs
a little from stone to stone. The picture is 32 pixels wide and the stones 16, so it
repeats without a seam. A tune is a list of notes, such as `[7, 11, 14, 11, 12, 16, 19, 16, …]` for the
hamlet. Each number is a note, in semitones above 220 Hz, and `None` is a rest. The files are 16-bit, one channel, 24,000 samples a second:
the one format the engine plays music from
([Music from a file](../audio/music.md#music-from-a-file)).

Run `python3 examples/gleamway/make-art.py` after a change; the next build turns each
PNG into a texture with a palette ([Assets and file names](../assets.md)). The code
asks for `wall.qoi`, the converted file's name.

### What is made in the code

No file at all: the meshes of the wall, the gate, the humming stone, the plate and the
glints of the hamlet (`world.rs`, from `Block` and `glint_mesh`), and all nine sound
effects (`Sound::tone` and `Sound::noise` in `setup`).

## A tour of the source

### How it is put together

Three files in `examples/gleamway/src/`:

| File | Lines | What is in it |
|---|---|---|
| `lib.rs` | 903 | The app; the screens; the menus; the settings and the save; the fade, the loading screen, the text box, the pause |
| `world.rs` | 827 | What happens in a level: arriving, what the game adds to it, walking, glints, the gate, the ways on, the HUD |
| `demo.rs` | 930 | The script that plays the game, what it notes on the way (`watch`), and the 33 checks |

**The screens** are one Bevy state, `Screen`, with seven values. The arrows are the
only ways from one to another:

```text
                 ┌──────────── OPTIONS ◄────────────┐
                 ▼   (back: to where it came from)  │
  Title ──► Options                               Paused ◄── START ──┐
    │                                               │  │             │
    │ NEW GAME / CONTINUE          RESUME, START ───┘  │ TITLE       │
    ▼                                               ▼  ▼             │
  (fade) ──► Loading ──► Talk ──► Game ─────────────────────────── Game
                │   (new game only) │
                └───────────────────┤ the plate: (fade) ──► Loading ──► Game, next level
                                    └ the beacon: Ending ──► (fade) ──► Title
```

**What the game keeps**, as resources:

| Resource | What it holds | Lives |
|---|---|---|
| `Settings` | Three volumes, 0 to 10 | For ever: `SettingsPlugin` reads it before `Startup` and stores it after a change |
| `Kept` | The character's scene, five meshes, five textures | The whole run of the program: loaded before the first level, so no level change unloads it |
| `Sounds` | Nine sound ids | The same |
| `Run` | One play through: the level, glints found and needed, seconds played, the gate's collision | Reset on the title screen |
| `Pending` | What to do when the fade has covered the screen: `Go::Level(n)` or `Go::Title` | A fade |
| `OptionsFrom` | The screen the options were opened from | |
| `Tune` | Which tune plays | |
| `demo::Demo`, `demo::Probe` | Who holds the controller; what the checks noted | |

**Its own components** are nearly all markers: `Session` (belongs to one play through:
despawned on the title screen), `Player`, `Pickup`, `Goal`, `Glint`, `Taken`, `Gate`, `GateCamera`,
`WayOn`, `Popup`, the four parts of the HUD, and one enum per menu (`TitleItem`,
`PauseItem`, `OptionsItem`) that says which item an entity is.

**The systems**, in the order they run. `Update` is one chain:

```text
PreStartup   (engine) the settings are read from their save
Startup      setup                    load what stays; make the sounds; bind the buttons
OnEnter(Title) open_title   OnEnter(Options) open_options   OnEnter(Paused) open_paused
OnEnter(Loading) open_loading         OnEnter(Talk), OnEnter(Ending) open_talk
OnExit(Loading)  world::arrive ─► world::furnish ─► world::open_hud
OnEnter(Game)    resume_clock

First        demo::checks             listens to and looks at the frame before
Update   1.  demo::attract            (Title only) who holds the controller?
         2.  title_menu, options_menu, pause_menu, curtain, talk     every screen
         3.  loading                  (Loading only) the bar; the level is in
         4.  world::walk ─► pick_up ─► gate ─► ways_on ─► pause      (Game only)
         5.  world::tidy, world::hud, volumes                        every screen
         6.  demo::watch              notes what happened this frame
PostUpdate   (engine) menus, fade, text box, tweens, cameras, autosave, settings
```

Group 2 answers messages (a menu item was chosen, the fade has covered the screen, the
text box is finished), so it must run on every screen. Group 4 is the game itself, and
`run_if(in_state(Screen::Game))` is all it takes to make the world stand still on
every other screen.

### The app

From `examples/gleamway/src/lib.rs`, lines 309-373:

```rust
    bevy_ps2::small_app()
        .add_plugins((
            Ps2Plugin,
            UiPlugin,
            AutosavePlugin,
            bevy_state::app::StatesPlugin,
        ))
        // `Saves` first: the settings are read from it before `Startup`.
        .insert_resource(Saves::new(GAME_ID, TITLE))
        .add_plugins(SettingsPlugin::<Settings>::new("settings").in_background())
        // The notice two frames ahead of a write and a second after it; a write every
        // five seconds at most.
        .insert_resource(Autosave::new(2, 50, 250).in_background())
        // ...
        .init_state::<Screen>()
        // ...
        .add_systems(
            OnExit(Screen::Loading),
            (world::arrive, world::furnish, world::open_hud).chain(),
        )
        // ...
        .add_systems(
            Update,
            (
                demo::attract.run_if(in_state(Screen::Title)),
                // The menus answer the kit's messages on whatever screen they are.
                (title_menu, options_menu, pause_menu, curtain, talk),
                loading.run_if(in_state(Screen::Loading)),
                // The game itself stands still on every other screen.
                (
                    world::walk,
                    world::pick_up,
                    world::gate,
                    world::ways_on,
                    pause,
                )
                    .chain()
                    .run_if(in_state(Screen::Game)),
                (world::tidy, world::hud, volumes),
                demo::watch,
            )
                .chain(),
        )
        .add_systems(First, demo::checks)
        .run();
```

- `small_app()` stands where other examples write `App::new()`. It is a Bevy app
  without Bevy's list of reflected types, 400 KB this game never reads, whether the
  engine's `reflect` feature is on or not. With the feature off, which is the default,
  `App::new()` makes no such list either and the two are the same
  ([What a game pays for what it does not use](../performance.md#what-a-game-pays-for-what-it-does-not-use)).
- Four plugins: the engine; `UiPlugin` for menus, panels, fades and text boxes
  ([Adding the plugin](../ui.md#adding-the-plugin)); `AutosavePlugin`; and Bevy's
  states.
- `Saves::new(GAME_ID, TITLE)` names the game's folder on the memory card. It is
  inserted before `SettingsPlugin` is added because that plugin reads the settings
  from it before `Startup` ([Saves](../saves.md)).
- `OnEnter` and `OnExit` systems run once, in the frame a state changes. What a level
  needs when it has arrived hangs on `OnExit(Screen::Loading)`: whichever screen comes
  next (the story, or the game), the level is set up exactly once.

### `setup`: what stays for the whole game

From `examples/gleamway/src/lib.rs`, lines 394-430:

```rust
    commands.insert_resource(Kept {
        walker,
        glint: meshes.add(world::glint_mesh()),
        // ...
        wall_picture: picture("wall.qoi"),
        // ...
    });
    commands.insert_resource(Sounds {
        pick: audio.add(Sound::tone(1320, 90, 200)),
        gate: audio.add(Sound::noise(500, 220)),
        // ...
    });
    audio.set_volumes(settings.volumes());

    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(PAUSE, Binding::Button(GamepadButton::Start));
    // L1 and R1 swing the camera too, at a steady speed: on a keyboard they are Q and E,
    // beside the mouse that is the right stick.
    actions.bind(
        SWING,
        Binding::Pair(GamepadButton::LeftTrigger, GamepadButton::RightTrigger),
    );
    actions.bind(SWING, Binding::Axis(GamepadAxis::RightStickX));
```

Three things happen here, and each is a rule worth knowing.

- **Load before the first level what must outlive every level.** When levels are
  switched, the engine unloads everything that was loaded since the level came in.
  The character, the five meshes and the five pictures are loaded here, before any
  level, so they stay ([The rule: what is unloaded](../levels.md#the-rule-what-is-unloaded)).
- **`settings` is already read.** `SettingsPlugin` did it in `PreStartup`, so the very
  first sound is at the volume the player chose last time.
- **Actions, not buttons.** The game names four things the player can do (`MOVE`,
  `JUMP`, `PAUSE`, `SWING`) and binds each to buttons once. Everywhere else the code
  asks "was `JUMP` pressed", so two ways of doing one thing (the stick *or* the d-pad)
  cost one more line here and nothing elsewhere
  ([An action map](../input/more.md#an-action-map)).

`setup` ends by spawning the autosave's notice: a `Text` with a `SaveNotice`, which the
engine fills with words while a save is written.

### The title screen and its menu

From `examples/gleamway/src/lib.rs`, lines 493-504:

```rust
    commands
        .spawn((
            Menu::list(40.0),
            Anchor::CENTRE.offset(0.0, 20.0),
            Transform::from_xyz(0.0, 0.0, Z_MENU),
            DespawnOnExit(Screen::Title),
        ))
        .with_children(|menu| {
            menu.spawn((TitleItem::New, MenuItem::button("NEW GAME")));
            menu.spawn((TitleItem::Continue, MenuItem::button("CONTINUE")));
            menu.spawn((TitleItem::Options, MenuItem::button("OPTIONS")));
        });
```

A menu is an entity with `Menu`, and its items are its children
([The smallest menu](../ui.md#the-smallest-menu)). The engine draws it, moves the
focus with the d-pad and sends a message when an item is chosen. Three more things
are on show:

- `Anchor` places it relative to the screen, inside the part every TV shows
  ([Anchors and the TV's safe area](../ui/hud.md#anchors-and-the-tvs-safe-area)).
- `DespawnOnExit(Screen::Title)` removes it when the state leaves `Title`. Every screen
  of this game spawns what it shows with such a marker, so no screen has code to clean
  up after itself.
- Each item also carries the game's own `TitleItem`: that is how the answer knows which
  item it was.

`open_title` does more than open a menu: it is also where a play through *ends*. It
despawns everything marked `Session`, unloads the level, resets `Run`, and unpauses
the clock (the way here may have been the pause menu).

From `examples/gleamway/src/lib.rs`, lines 534-576:

```rust
    for message in chosen.read() {
        let Ok(item) = items.get(message.item) else {
            continue;
        };
        let level = match item {
            // ...
            TitleItem::Continue => {
                // Whatever is wrong with the slot, `from_bytes` says so: no panic and no
                // half-filled progress.
                let progress = saves
                    .load_slot(0)
                    .and_then(|bytes| Progress::from_bytes(&bytes));
                let Ok(progress) = progress else {
                    audio.play(sounds.refuse, 255);
                    continue;
                };
                // ...
                (progress.level as usize).min(PLACES.len() - 1)
            }
            // ...
        };
        audio.play(sounds.choose, 255);
        // The menu stops listening while the screen fades.
        if let Ok(mut menu) = menus.get_mut(message.menu) {
            menu.active = false;
        }
        leave(Go::Level(level), &mut fade, &mut pending);
    }
```

`title_menu` reads `MenuChosen` messages
([Answering the messages](../ui.md#answering-the-messages)). `items.get(message.item)`
fails for an item of another menu, so the three menu systems can all run on every
screen and each answers only its own. CONTINUE is always on the menu; with no save, or
a damaged one, it plays a low note and nothing else happens. The last line does not
change the screen. It starts a fade and leaves a note of what to do next.

### The curtain: fade, switch, loading screen

From `examples/gleamway/src/lib.rs`, lines 679-696:

```rust
    if covered.read().count() == 0 {
        return;
    }
    match pending.0.take() {
        Some(Go::Level(level)) => {
            // The level in play goes, with the wall and the glints the game put into it
            // (children of its root), and the next comes in a part each frame.
            run.level = level;
            run.works = None;
            levels.switch_to(PLACES[level].name);
            next.set(Screen::Loading);
        }
        Some(Go::Title) => {
            next.set(Screen::Title);
            fade.uncover(FADE);
        }
        None => fade.uncover(FADE),
    }
```

This is the pattern for every change of place in the game. `leave` called
`fade.cover(CURTAIN, FADE)`: the screen goes black over 0.3 seconds. When nothing of
the old screen is left, the engine sends `FadeCovered`, and only then does `curtain`
swap things, where no one can see it
([Fades between screens](../ui/screens.md#fades-between-screens)).

`levels.switch_to("Pond")` is one call for a great deal: the level in play is
despawned and unloaded with everything loaded since it came, and the new one is loaded
a part each frame ([Switching and unloading levels](../levels.md#switching-and-unloading-levels)).
Meanwhile the state is `Loading`, whose screen is a word and a bar:

From `examples/gleamway/src/lib.rs`, lines 727-745:

```rust
    match levels.progress() {
        Some(done) => {
            for mut bar in &mut bars {
                if bar.value != done {
                    bar.value = done;
                }
            }
        }
        // No switch under way any more: the level is in play.
        None if levels.scene().is_some() => {
            // ...
            fade.uncover(FADE);
        }
        None => {}
    }
```

`progress()` goes from 0 to 1 while the level comes in
([A loading screen](../levels.md#a-loading-screen)); when the level is in, the state
becomes `Talk` for a new game and `Game` otherwise. The curtain is still down all
this time. The loading screen is seen anyway because it is drawn *above* the fade: its
`Transform`'s z is `Z_LOADING`, which is `Fade::Z + 1.0`. In 2D a higher z is drawn on
top; the HUD is at 10, menus at 30, the text box at 40, the fade at 1000, the loading
screen and the save's notice above it.

### Arriving: the spawn point, the character, the camera

`world::arrive` runs once when `Loading` is left. It sets the sky's colour, starts the
level's tune, and asks the level where the character goes:

From `examples/gleamway/src/world.rs`, lines 320-324:

```rust
    let start = scenes
        .spawn_point(level, "Start")
        .map_or(Vec3::ZERO, |at| at.translation);
    let behind = start + Vec3::new(0.0, CAMERA_HEIGHT, CAMERA_DISTANCE);
    (run.start, run.glints, run.total, run.needed) = (start, 0, 0, 0);
```

The character is spawned once per play through and *moved* on later arrivals. The system
finds it by what it is, with a query for `Player`: if there is one, it goes to the start; if
there is none yet, it is made. It is not a child of the level, so a level change does not
take it away; the `Session` marker does, on the way back to the title:

From `examples/gleamway/src/world.rs`, lines 330-356:

```rust
        Ok((player, mut at, mut character)) => {
            *at = Transform::from_translation(start);
            character.rising = 0.0;
            player
        }
        Err(_) => {
            let player = commands
                .spawn((
                    Player,
                    Session,
                    Character::default(),
                    // The wait between two footsteps.
                    Cooldown::new(0.3),
                    // Sounds in the world are heard from where the character stands.
                    SoundListener,
                    BlobShadow::new(0.45),
                    Collider::sphere(0.35)
                        .with_offset(Vec3::Y * 0.65)
                        .with_layers(PLAYER, THINGS),
                    Transform::from_translation(start),
                ))
                .id();
            scenes.spawn_under(kept.walker, player, &mut commands);
            player
        }
    };
    match cameras.single_mut() {
```

Read this as a list of what the character *is*, one engine component per line:

| Component | What it gives | Chapter |
|---|---|---|
| `Character` | A body that walks, jumps and falls against collision | [The character controller](../characters.md#the-character-controller) |
| `Cooldown::new(0.3)` | A timer that says "not yet" for 0.3 seconds after each use: the wait between footsteps | [Time](../time.md) |
| `SoundListener` | Sounds placed in the world are heard from here | [Who listens](../audio/volumes-and-places.md#who-listens) |
| `BlobShadow` | A round shadow on the floor under it | [Blob shadows](../lighting/shadows-and-sky.md#blob-shadows) |
| `Collider` | A ball that the engine tests against other colliders: on layer `PLAYER`, noticing layer `THINGS` | [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) |

The camera is found or made in the same way, by its `FollowCamera`:

From `examples/gleamway/src/world.rs`, lines 365-368:

```rust
            let follow = FollowCamera::new(player)
                .at(CAMERA_DISTANCE, CAMERA_HEIGHT)
                .swing(Swing::Fixed)
                .walls(level);
```

It is spawned with a `Camera3d`, `CameraPriority(1)`, a `CameraShake`, a
`CameraBlend::new(0.6)` and the `Session` marker.

- `.walls(level)` keeps the camera out of the level's walls: when one is between it
  and the character, it comes nearer
  ([The right stick, and keeping out of walls](../camera.md#the-right-stick-and-keeping-out-of-walls)).
- `.swing(Swing::Fixed)`: the camera stays on the side its `yaw` says and never swings
  round by itself ([Which side it stands on](../camera.md#which-side-it-stands-on)).
  That makes walking simple (below) and lets the script know where "up" leads.
- `CameraPriority(1)`: each level's file brings a camera of its own, with priority 0.
  The picture comes from the camera with the highest priority, so this one wins and
  the level's is never looked through
  ([Several cameras and glides between them](../camera/more-cameras.md#several-cameras-and-glides-between-them)).

On a later arrival the camera is put behind the start and its `walls` is set to the new level; the old level's id
names nothing any more.

`arrive` ends with the save. If the level was reached on foot (`run.save_due`), it
hands the progress to the autosave with one call,
`autosave.request_slot(0, &progress.summary(), run.seconds as u32, progress.to_bytes())`:
slot 0, a line for the title screen to show, a stamp, and the bytes.
The game only *asks*. The engine shows the notice first, writes two frames later, and
keeps the notice up for a second ([Saves](../saves.md)). What is written is `Progress`:
a level, a number of glints and the seconds played, turned into bytes by the
`SaveData` trait near the top of `lib.rs`.

### Furnishing: what the game adds to a level

`world::furnish` runs right after. In the hamlet everything it adds is made in code,
and every entity gets `ChildOf(root)`, the level's root, so that it leaves with the
level:

From `examples/gleamway/src/world.rs`, lines 458-486:

```rust
        commands.spawn((
            Mesh3d::new(kept.stone, white).textured(kept.stone_picture),
            SoundEmitter::looped(sounds.hum, HUM_RANGE).with_volume(220),
            Tween::scale(Vec3::ONE, Vec3::splat(1.08), 0.5)
                .ease(Ease::QuadraticInOut)
                .repeat(Repeat::PingPong),
            Transform::from_translation(STONE_AT),
            ChildOf(root),
        ));
        for at in GLINTS {
            // A turn in three steps of a third: a rotation tween goes the short way round.
            let third = |n: f32| Quat::from_rotation_y(n * core::f32::consts::TAU / 3.0);
            commands.spawn((
                Glint,
                Mesh3d::new(kept.glint, GOLD),
                things(Collider::sphere(0.55)),
                Tween::rotate(third(0.0), third(1.0), 0.5)
                    .then(third(2.0), 0.5)
                    .then(third(3.0), 0.5)
                    .repeat(Repeat::Loop),
                Transform::from_translation(at),
                ChildOf(root),
            ));
        }
        // What the wall and the gate stop. A level made in code has no scene: its
        // collision is handed to `Scenes` and gets an id like a loaded one. It was made
        // after the first `switch_to`, so it is unloaded with the level.
        run.works = Some(scenes.add_collision(works(true)));
        (run.total, run.needed) = (GLINTS.len() as u32, NEEDED);
```

- **The humming stone** is three components beside its mesh and its place. A
  `SoundEmitter` is a looped sound that belongs to a place: louder the nearer the
  listener comes, silent beyond `HUM_RANGE`, 16 m
  ([Sounds placed in the world](../audio/volumes-and-places.md#sounds-placed-in-the-world)).
  A `Tween` moves a value from one end to another over a time; this one swells the
  stone by 8 % and back, for ever ([Time, tweens and random numbers](../time.md)).
- **A glint** turns by a tween too: three steps of a third of a turn, looped. It has a
  `Collider` on layer `THINGS` that notices nothing (`with_layers(THINGS, 0)`), so two
  glints never make a pair; the player's collider notices them.
- **The wall's collision.** The level's own collision comes from its file. What the
  game builds needs collision too: `works(true)` returns the triangles of the wall,
  the stone and the shut gate as a `Collision`, and `scenes.add_collision` gives it an
  id.

Before these lines `furnish` spawns the wall, the gate, a second camera that looks at
the gate (`FixedCamera::new(gate)`, priority 0, so not in use yet), and the plate, whose
collider is a **trigger**: `.as_trigger()` makes the engine send a message when
something enters it
([Trigger zones](../collision/colliders-and-triggers.md#trigger-zones)).

In the pond nothing is placed by coordinates. The level's file says where things are:

From `examples/gleamway/src/world.rs`, lines 487-515:

```rust
    } else {
        // The pond: the level's file says where things are. Its gems are `PropSpawn`
        // objects with a `Pickup` property of the level's own (here the component
        // `Pickup`), and they turn by the prop's `Rotate` property; the game makes them
        // glints that bob.
        for (entity, at) in &pickups {
            let (low, high) = (at.translation, at.translation + Vec3::Y * 0.25);
            commands.entity(entity).insert((
                Glint,
                things(Collider::sphere(0.55)),
                Tween::translate(low, high, 0.8)
                    .ease(Ease::QuadraticInOut)
                    .repeat(Repeat::PingPong),
            ));
            run.total += 1;
        }
        // The end is at the object with the `Goal` property: a trigger around the
        // beacon, which hums.
        for goal in &goals {
            commands.spawn((
                WayOn,
                things(Collider::cuboid(Vec3::new(1.3, 1.5, 1.0))).as_trigger(),
                SoundEmitter::looped(sounds.hum, HUM_RANGE).with_volume(220),
                Transform::from_translation(goal.translation),
                ChildOf(root),
            ));
        }
        // FOG (not merged yet): the pond is where the level's fog will be switched on,
        // and switched off again in `open_title`.
```

`pickups` is `Query<(Entity, &Transform), With<Pickup>>`: the level's five `Gem.…` empties,
which got a `Pickup` from their property. Each already has a gem as its child (its
`PropSpawn`) that turns (the prop's `Rotate`). The game *adds* three components to the same
entity, and it is a glint that bobs. Behaviour set in Blender and behaviour added in code
sit on one entity. `goals` finds the empty with the `Goal` property in the same way; its
name in Blender does not matter.

### Walking

`world::walk` is the longest system. Its middle:

From `examples/gleamway/src/world.rs`, lines 626-666:

```rust
    let player = actions.player(Port::ONE);
    let listening = !fade.active() && !run.leaving;
    let stick = if listening {
        player.axis(MOVE)
    } else {
        Vec2::ZERO
    };
    // ...
    let velocity = (away * stick.y + right * stick.x) * SPEED;
    let jump = listening && player.just_pressed(JUMP);
    let mut feet = character.walk(collision, at.translation, velocity, jump, seconds);
    // The wall and the gate are a second `Collision`, the game's own: pushed out of it
    // the same way a character is pushed out of the level's walls.
    if let Some(works) = run.works.and_then(|works| scenes.collision(works)) {
        let waist = works.push_out(feet + Vec3::Y * character.waist, character.radius);
        (feet.x, feet.z) = (waist.x, waist.z);
    }
    if feet.y < DROWNED {
        // Into the pond: back to where the level began, with a splash and a jolt.
        feet = run.start;
        character.rising = 0.0;
        shake.add(0.6);
        audio.play(sounds.splash, 255);
    }
    at.translation = feet;
```

- `actions.player(Port::ONE)` is the first controller seen through the action map.
  `axis(MOVE)` is the stick or the d-pad, whichever is pushed.
- `listening`: while the screen fades, or after the way on was stepped on, the
  character is asked for nothing. The system still runs, so gravity still works.
- `character.walk(…)` moves the feet against the level's collision, exactly as in
  [`scene`](scene.md#walk-from-the-stick-to-a-step), with a jump this time.
- Then the same position is pushed out of the game's *own* collision, the wall and the
  gate. `push_out` moves a ball out of walls; only x and z are taken from the answer,
  so the wall stops the character without lifting it.
- Under −1.1 m the character is in the water: back to the start, with `shake.add(0.6)`
  for a jolt of the camera ([Camera shake](../camera/more-cameras.md#camera-shake)).

The lines left out turn the stick by the camera's `yaw`. Because the camera never
swings by itself, "up" on the stick is north until the player turns the camera with
L1, R1 or the right stick, which the same system does by changing `follow.yaw`.

After moving, `walk` plays a footstep when the `Cooldown` allows one, each at a pitch
drawn from the engine's `Rng` (random numbers that come out the same on every run),
and switches between "Walk" and "Idle".

### Glints, the gate, the way on

From `examples/gleamway/src/world.rs`, lines 704-731:

```rust
    for other in overlaps.touching(player) {
        let Ok(at) = glints.get(other) else {
            continue;
        };
        run.glints += 1;
        audio.play(sounds.pick, 255);
        // The pop: a little larger, then gone. `tidy` despawns it when the tween ends.
        commands.entity(other).remove::<Collider>().insert((
            Taken,
            Tween::scale(Vec3::ONE, Vec3::splat(1.6), 0.1)
                .ease(Ease::QuadraticOut)
                .then(Vec3::splat(0.02), 0.18)
                .ease(Ease::QuadraticIn),
        ));
        // A "+1" where the glint is on screen, that drifts up (y grows downwards on
        // the screen) and goes.
        if let Some(on_screen) = view.world_to_screen(at.translation()) {
            // ...
        }
    }
```

`Overlaps` is the engine's list of colliders that touch this frame;
`overlaps.touching(player)` gives everything the player's ball touches. A glint that is
touched is not despawned at once. Its collider is removed (so it cannot be taken
twice), it gets a `Taken` marker and a tween that pops it, and `world::tidy` despawns
it when the tween has finished. The "+1" is 2D text placed where a 3D point is on the
screen: `View::world_to_screen`
([World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world)).
It is spawned with a tween that lifts it and a `Delay`, a timer that runs once; `tidy`
despawns the text when the delay is over.

From `examples/gleamway/src/world.rs`, lines 747-771:

```rust
    if run.gate_open || run.needed == 0 || run.glints < run.needed {
        return;
    }
    run.gate_open = true;
    if let Some(works) = run.works {
        // The same triangles without the gate, in the old collision's place.
        scenes.set_collision(works, self::works(false));
    }
    for (gate, at) in &gates {
        let sunk = at.translation - Vec3::Y * (WALL_HEIGHT + 0.1);
        commands
            .entity(gate)
            .insert(Tween::translate(at.translation, sunk, GATE_SINKS).ease(Ease::CubicInOut));
        // PARTICLES (not merged yet): dust along the gate's foot while it sinks.
    }
    audio.play(sounds.gate, 255);
    for mut shake in &mut shakes {
        shake.add(0.45);
    }
    // Cut over to the camera at the gate (it glides: it has a `CameraBlend`), and back
    // when its delay is over (`tidy`).
    for (mut priority, mut delay) in &mut watchers {
        priority.0 = 2;
        delay.restart();
    }
```

Opening the gate is four separate things, and the picture is the least of them:

1. **Collision**: a `Collision` is not edited in place. The game builds the same
   triangles again without the gate and puts them in the old one's place
   (`set_collision`). From this frame on the gate stops nothing, though it has only
   begun to sink.
2. **The picture**: a tween moves the gate's entity 2.5 m down over 1.2 seconds.
3. **Feel**: a burst of noise and a shake of every camera.
4. **The view**: the gate's camera gets priority 2, above the follow camera's 1, and
   the picture goes over to it. Both cameras carry a `CameraBlend`, so the view glides
   across. `tidy` sets the priority back to 0 when the camera's `Delay` of 1.5 seconds
   has run out, and the view glides home.

`world::ways_on` reads the `OverlapStarted` messages of the two triggers. On the plate
it adds the level's glints to `run.carried`, sets `save_due` and calls `leave` with the
next level: the curtain again. At the beacon there is no next level, and it sets the
state to `Ending`.

### The HUD

`world::open_hud` spawns the panel in the corner once per play through
(`Anchor::TOP_LEFT` puts it in the top left corner of the safe area), with the count
and the bar as its *children*, placed from the panel's middle
([Panels, bars and icons](../ui/hud.md#panels-bars-and-icons)). `world::hud` keeps
them right, with two small habits worth copying: it returns at once in a frame in
which `Run` did not change (`run.is_changed()`), and it writes a `Text` only when its
words differ, because a write makes the engine draw it anew.

### Options: settings that are kept, and three kinds of sound

The options are a menu of three sliders, `MenuItem::slider(label, value, 0, 10).step(2)`
([Toggles and sliders](../ui.md#toggles-and-sliders)). The answer:

From `examples/gleamway/src/lib.rs`, lines 625-653:

```rust
    for message in changed.read() {
        let value = message.value.clamp(0, 10) as u8;
        let sample = match items.get(message.item) {
            // ...
            Ok(OptionsItem::Voice) => {
                settings.voice = value;
                Some((sounds.speak, Group::Voice))
            }
            _ => None,
        };
        // The controls first, so that the sample is heard at the new level.
        audio.set_volumes(settings.volumes());
        if let Some((sound, group)) = sample {
            audio.play_with(
                sound,
                Playback {
                    group,
                    ..Default::default()
                },
            );
        }
    }
```

- A slider sends `MenuChanged` with its new value. The system writes it into the
  `Settings` resource, and that is all the saving the game does: `SettingsPlugin`
  notices the change and writes the settings to the card once they have stopped
  changing for half a second ([Saves](../saves.md)).
- Every sound belongs to a group: music, effects or voice. `set_volumes` sets how loud
  each group is, and `play_with(sound, Playback { group, .. })` says which group a
  sound is in; plain `audio.play` is the effects group
  ([Volume controls](../audio/volumes-and-places.md#volume-controls-master-music-effects-voice)).
  Moving a slider plays a note in its own group, so the player hears what it does.

The options can be opened from the title and from the pause menu. `OptionsFrom`
remembers which, and going back sets the state to it.

### Pause, and the text box

From `examples/gleamway/src/lib.rs`, lines 819-823:

```rust
fn pause(actions: Res<Actions>, fade: Res<Fade>, mut next: ResMut<NextState<Screen>>) {
    if actions.player(Port::ONE).just_pressed(PAUSE) && !fade.active() {
        next.set(Screen::Paused);
    }
}
```

Pausing takes two things ([Pause](../ui/screens.md#pause)). Leaving the state `Game`
stops the game's own systems, because they have `run_if(in_state(Screen::Game))`.
`open_paused` calls `clock.pause()` on `Time<Virtual>`, which stops what the *engine*
moves by the game's clock: the glints' tweens,
the windmill, the animations. Menus, fades and the save's notice run on real time and
go on. `resume_clock`, on entering `Game`, starts the clock again.

The story at the start and the line at the end are a `TextBox` on a panel
(`open_talk`): it types 30 letters a second, three lines to a page, and sends
`TextBoxFinished` when the last page has been read
([A text box that types](../ui/screens.md#a-text-box-that-types)). `talk` then goes on:
to `Game` after the story, to the title (behind the curtain) after the end.

### The script: a game that plays itself

`demo.rs` holds no game. It holds a second player. `attract` decides once, on the
title screen:

From `examples/gleamway/src/demo.rs`, lines 205-219:

```rust
    demo.waited += 1;
    let asked = bevy_ps2::self_play_asked();
    if !bevy_ps2::self_play() || (!gamepads.is_empty() && !asked) {
        // A player: the real clock from here on.
        demo.decided = true;
        *clock = TimeUpdateStrategy::Automatic;
        println!("a controller is plugged in: the game is yours");
    } else if demo.waited >= ATTRACT {
        demo.decided = true;
        demo.running = true;
        let script = script();
        let why = if asked { "asked" } else { "no controller" };
        println!("{why}: the game plays itself, {} frames", script.frames());
        controllers.play(Port::ONE, script);
    }
```

`controllers.play(Port::ONE, script)` puts a `Recording` in the place of the
controller in port 1. A recording is a list of "hold these buttons and this stick for
so many frames". The game cannot tell it from a person: the menus, `Actions` and
`walk` all read the same controller
([Recorded input for tests](../input/more.md#recorded-input-for-tests),
[Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

The script is written in terms of the game, not of frames:

From `examples/gleamway/src/demo.rs`, lines 145-153:

```rust
    // The hamlet: the five glints. The fourth opens the gate, and the fifth lies
    // before it.
    script.at = Vec2::new(0.0, 8.0);
    for glint in GLINTS {
        script.walk_to(glint.x, glint.z);
    }
    // Through the gate (it stops nothing from the moment it begins to sink) and onto
    // the plate. Then the fade, the loading screen, and the autosave's notice.
    script.walk_to(PAD_AT.x, PAD_AT.z).wait(90);
```

`walk_to` works out which way to hold the stick and for how many frames, from where
the script believes the character is (`script.at`). That is dead reckoning: nobody
looks where the character really is. It works for two reasons. The camera never swings
by itself, so "up" is always north. And while the script plays, the clock goes exactly
one PAL frame (20 ms) each frame, whatever the machine's speed: `main` sets
`TimeUpdateStrategy::ManualDuration`, and `attract` hands the real clock back when a
person plays. So a frame of holding the stick is always `SPEED * 0.02` metres.

### `watch` and `checks`

`demo::watch` runs last in `Update` and writes down what happened into the resource
`Probe`: each new screen as a letter, each menu choice, the settings after each write,
the memory figures on each arrival. `demo::checks` runs first in the next frame, when
the picture and the sound of the frame before are complete, listens (`audio.peak()`)
and looks (`Snapshot`), and when the recording is over it judges everything at once.
One example of noting and judging:

From `examples/gleamway/src/demo.rs`, lines 435-445:

```rust
    if let Some(works) = run.works.and_then(|works| scenes.collision(works)) {
        let hit = works
            .ray(GLINTS[4].with_y(1.0), Vec3::NEG_Z, 6.0)
            .map(|hit| hit.distance);
        if !run.gate_open && probe.ray_shut.is_none() {
            probe.ray_shut = hit;
        }
        if run.gate_open && probe.ray_open.is_none() {
            probe.ray_open = Some(hit);
        }
    }
```

A ray is cast north from the fifth glint against the game's own collision
([Rays](../collision.md#rays)). While the gate is shut it must stop after 2.85 m, at
the gate's face; once open, the same ray must hit nothing in 6 m. That proves what the
player feels, without a player.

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

All of them are judged once, five frames after the script's last frame: 1,516 frames of
script after 50 of waiting, about half a minute. Before the checks the program prints
the figures they were judged on; the numbers below are from a run on a PC.

**Menus (the first four).** The script's whole path through the game is one string,
`TOTLKGLGPGPOPGETLGPTOT`: a letter for each screen as it came (T title, O options,
L loading, K the story, G game, P paused, E ending). One wrong press, or one screen
that takes longer than the script waits, and the string differs. "Every choice" is the
string `T2 T0 P0 P1 P0 T1 P2 T2`: which item was chosen on which screen, so a menu
whose focus did not move where the d-pad sent it is found out. The story must come to
two pages (`TextBox::pages`).

**The hamlet (the next eight).** On stepping on the plate the count is 5, the HUD's
text is "GLINTS 5/5" and its bar is full. The ray described above stops 2.85 m away at
the shut gate and goes through the open one. The gate's entity is more than 2 m down
and the character is north of the wall. The gate's camera was in use for more than 30
frames (75) and has its priority back at 0. In no frame of play (903 of them) was
anything of the level between the character's head and the camera, though in more
than 20 (109) a wall stood between the head and the place the camera wanted: the
camera really was pushed in, not merely lucky. The HUD's panel, count and level name
lie inside the safe area, and the panel exactly in its top left corner.

**Levels (the next four).** Three levels came in, each behind a loading screen of at
least 5 frames (12, 7, 7) whose bar grew at least 4 times. The second visit to the
pond (through CONTINUE) leaves exactly as much video memory free, and as many meshes
and scenes, as the first, so nothing leaks from visit to visit; and the hamlet's
figure differs, so the comparison is not between two numbers that are always equal.
Back on the title the figures are those of the title before, with more video memory
free than in the hamlet and no less than in the pond (the pond has no texture). Each of the five fades had a frame in which the four
corners of the picture were the curtain's colour.

**The save (the next four).** One write, reported as done, with the notice already on
screen in the frame of the write. The notice was up for at least 50 frames (52) and
is gone. The slot's summary is "THE POND  5 GLINTS", its bytes read back as the very
`Progress` that was asked to be saved, and its stamp is the seconds played. After
CONTINUE the run is in level 1 with 5 glints carried.

**The settings (the next three).** A read was tried before `Startup`; after the first
visit to the options all three are 10; and the last two writes hold "music 0", then
"all 10", each read back from the card equal to the resource.

**Sound (the next seven).** These listen to the mixed output (`Audio::peak`, the
loudest sample of the last frame). The title's music is heard. With the music slider at
0, frames in which no effect plays are exactly silent, yet the music's position still
moves: it is muted, not stopped. The effects slider's note is heard; the voice
slider's note is silent while the voice group is at 0 although a voice is busy playing
it, and heard when the slider is up again. The beacon's hum, measured while the
character crosses the pond with the music off, is louder in each nearer quarter of its
16 m (5,442, 10,985, 16,527, 20,357) and silent beyond. In the hamlet no voice is busy
at some moment out of the stone's range, and one always is within it. And at least 4
of the pond's glints were taken on the way: the hops landed.

**Time and memory (the last two).** Every phase of play was timed, and the heap's peak
(3,398 KB) is under 8 MB.

What some of them prove less than their names say:

| Check | The catch |
|---|---|
| the settings were read, or were not there yet, before the game began | It only asks that reading was *tried* (`SettingsFile::loaded` is not `None`). A read that failed for any reason passes |
| frames of play were timed (on a console: and the worst fits a PAL frame) | On a PC and the web it proves only that more than 250 frames of each level were measured. The 20 ms budget is a check on a console alone; the PC run above printed "at or over" and still passed |
| the heap stays far inside the console's | The limit is 8 MB, a loose bound. The figure to watch is the printed one |
| four of the pond's five glints were taken on the way | It allows one missed hop (the run above took all five) |
| every choice was the item the focus was on | The BACK button of the options is never chosen: the script always leaves with △ |
| the camera is never behind a wall of the level | It tests the level's own collision. The wall the game builds in code is not in it, and the follow camera does not know that wall either |
| the title menu's focus starts on NEW GAME and goes down to OPTIONS | Only the first four values of the focus are compared (0, 1, 2, then 0 on the next title screen) |

## Ideas to change

Each row is one small edit. "Run" means the change was made in a copy of the example
and `./x pc gleamway --test` was run on it; all 33 checks pass before any change. The
script that plays the game is strict about time and place, so several small changes
that play well by hand still fail a check: the last column says which, and why. Put a
file back with `git checkout examples/gleamway`.

| Change | What happens | How it was verified |
|---|---|---|
| The gate asks for every glint: in `src/world.rs`, `pub const NEEDED: u32 = 4;` becomes `5` | The bar of the HUD is full only at the fifth glint, and the gate stays shut until then. (The story's text still says FOUR: it is a plain string) | Run: all 33 checks still pass. The script collects all five before it walks to the gate, so it never notices |
| Finer sliders: in `options_menu` in `src/lib.rs`, `.step(2)` becomes `.step(1)` | A press of left or right moves a slider by one of ten instead of two, so ten presses go from silent to full | Run: 28 passed, 5 failed. The script presses a fixed number of times and now ends at other values: "each change was stored once it had settled, and reads back", "with its control at nothing the music is silent, and plays on", and the three checks of the effects, the voice and the beacon's loudness |
| A slow curtain: `const FADE: f32 = 0.3;` becomes `1.0` | Every change of screen takes a second to go black and a second to come back | Run: 11 passed, 22 failed, the first being "the screens came in the script's order". The script waits a fixed number of frames at each screen; with 0.7 s more each way it presses buttons while the screen is still black. By hand the game plays as before, only slower |
| A short notice: `Autosave::new(2, 50, 250)` becomes `Autosave::new(2, 10, 250)` | The notice `SAVING - DO NOT REMOVE THE MEMORY CARD` is on screen for a fifth of a second after the write instead of a whole one | Run: 32 passed, 1 failed: "the notice stayed for a second and is gone", which wants the notice counted on at least 50 frames |
| A faster walk: in `src/world.rs`, `pub const SPEED: f32 = 4.5;` becomes `6.0` | The character walks a third faster. The script steers towards places and does not count steps, so it still finds every glint | Run: all 33 checks still pass |
| A camera that ignores walls: in `arrive` in `src/world.rs`, delete `.walls(level)` so the line ends `.swing(Swing::Fixed);` | Near the hut and the wall the camera goes through them, and the picture shows their inside | Run: 32 passed, 1 failed: "the camera is never behind a wall of the level" |
| A story of one page: `STORY` becomes `"THE GATE OF THE HAMLET IS SHUT. FIND FOUR GLINTS."` | The text box at the start shows one page; one press of ✕ closes it | Run: 32 passed, 1 failed: "the story is two pages in a text box" |
| Swap the tunes: in `PLACES`, exchange `"hamlet.wav"` and `"pond.wav"` | The slow tune plays in the hamlet and the walking tune at the pond; the crossfade at the gate goes the other way | All 33 pass: they compare loudness, not tunes (the title's music is at 3,248 where it was at 5,182) |
| Another sky: in `PLACES`, the hamlet's `sky: Color(150, 200, 235)` becomes `Color(235, 170, 120)` | An evening sky over the hamlet | All 33 pass |
| Another tune: in `make-art.py`, change the list of notes of `write_tune("hamlet", …)` (semitones above 220 Hz, `None` is a rest) and run `python3 examples/gleamway/make-art.py` | `assets/hamlet.wav` is written again with your notes; a longer list is a longer file on the disc | Two notes changed: the script writes the file and all 33 pass |
| Move a gem of the pond: in `examples/hopper/art/Pond.blend`, move one `Gem.…` object, export, and copy `LVL_Pond.glb` to `examples/gleamway/assets/levels/` | The glint is where you put it: at the pond, the game reads the places from the level's file | The first gem moved by a metre and a half: all 33 pass, for the script still comes near enough |

## Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `TextureId` at `src/lib.rs` line 252 |
| [Text](../2d/text.md) | `Text` at `src/demo.rs` line 347; `TextStyle` at line 477; `Align` at `src/lib.rs` line 779; `VAlign` at line 780 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/world.rs` line 608; `.animation` at line 681 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/world.rs` line 681 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/gate.png` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/demo.rs` line 534; `Sound` at `src/lib.rs` line 408; `SoundId` at line 263; `Voice` at line 296 |
| [Music from a file](../audio/music.md) | `.crossfade_music` at `src/lib.rs` line 446 |
| [Volume groups, fades and crossfades](../audio/volumes-and-places.md#volume-groups-fades-and-crossfades) | `.set_volumes` at `src/lib.rs` line 418; `Group` at line 634; `Playback` at line 647 |
| [Sounds placed in the world](../audio/volumes-and-places.md#sounds-placed-in-the-world) | `SoundEmitter` at `src/world.rs` line 460; `SoundListener` at line 344 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 311; `small_app` at line 309 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/world.rs` line 85; `Value` at line 85 |
| [Properties that become components](../blender-properties.md#properties-that-become-components) | `FromProperty` at `src/world.rs` line 84; `Value` at line 85 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [Your own properties](../blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 324; `Properties` at `src/world.rs` line 85 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/demo.rs` line 335; `SceneId` at `src/lib.rs` line 220 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Hamlet.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Hamlet.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Flag.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](../blender/names.md#marker-names-name-name001-name002) | `.marker` at `src/demo.rs` line 606 |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/demo.rs` line 545 |
| [Fixed cameras and cameras on a rail](../camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail) | `FixedCamera` at `src/world.rs` line 442 |
| [Camera shake](../camera/more-cameras.md#camera-shake) | `CameraShake` at `src/world.rs` line 378 |
| [Several cameras and glides between them](../camera/more-cameras.md#several-cameras-and-glides-between-them) | `CameraPriority` at `src/demo.rs` line 546; `CameraBlend` at `src/world.rs` line 380; `Ease` at line 443 |
| [World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/world.rs` line 720; `View` at line 694 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/world.rs` line 311 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/world.rs` line 262; `.collision` at `src/demo.rs` line 435; `.push_out` at `src/world.rs` line 656 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [Rays](../collision.md#rays) | `.ray` at `src/demo.rs` line 437; `.segment` at line 643 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/world.rs` line 346; `Overlaps` at line 693; `.with_layers` at line 348; `OverlapStarted` at line 777 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `.as_trigger` at `src/world.rs` line 452; `OverlapStarted` at line 777 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/demo.rs` line 534 |
| [Disc images](../disc-images.md#disc-images) | `"SLUS_990` at `src/lib.rs` line 51 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/demo.rs` line 198; `GamepadButton` at line 76 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/demo.rs` line 218 |
| [An action map](../input/more.md#an-action-map) | `Actions` at `src/lib.rs` line 383; `Action` at line 73; `Binding` at line 420 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/demo.rs` line 61; `self_play` at line 207 |
| [Switching and unloading levels](../levels.md#switching-and-unloading-levels) | `Levels` at `src/demo.rs` line 335 |
| [A loading screen](../levels.md#a-loading-screen) | `Loading` at `src/demo.rs` line 320 |
| [Spawn points](../levels/placing.md#spawn-points) | `.spawn_point` at `src/world.rs` line 321 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [Markers and templates](../levels/placing.md#markers-and-templates) | `.marker` at `src/demo.rs` line 606 |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 473 |
| [Sub-states and pausing](../lifecycle/pause.md) | `Virtual` at `src/lib.rs` line 464 |
| [States](../lifecycle/states.md) | `OnEnter` at `src/lib.rs` line 339; `OnExit` at line 343; `NextState` at line 532; `DespawnOnExit` at line 491 |
| [Update systems](../lifecycle/update.md) | `run_if` at `src/lib.rs` line 353 |
| [Blob shadows](../lighting/shadows-and-sky.md#blob-shadows) | `BlobShadow` at `src/world.rs` line 345 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/world.rs` line 423; `Camera3d` at line 370 |
| [Materials](../models/materials.md) | `.textured` at `src/world.rs` line 423 |
| [A save by name](../saves.md#a-save-by-name) | `Saves` at `src/demo.rs` line 337; `SaveError` at `src/lib.rs` line 143 |
| [Typed saves and versions](../saves.md#typed-saves-and-versions) | `SaveData` at `src/lib.rs` line 135; `SaveWriter` at line 139; `SaveReader` at line 143 |
| [Writing while the game goes on](../saves.md#writing-while-the-game-goes-on) | `.in_background` at `src/lib.rs` line 318 |
| [Save slots](../saves/slots-settings-autosave.md#save-slots) | `Slot` at `src/demo.rs` line 516 |
| [Settings that are kept](../saves/slots-settings-autosave.md#settings-that-are-kept) | `SettingsPlugin` at `src/lib.rs` line 318; `SettingsFile` at `src/demo.rs` line 339 |
| [An autosave with its notice](../saves/slots-settings-autosave.md#an-autosave-with-its-notice) | `AutosavePlugin` at `src/lib.rs` line 313; `Autosave` at `src/demo.rs` line 340; `Autosaved` at line 344; `SaveNotice` at line 347 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/demo.rs` line 742 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Delay` at `src/world.rs` line 445; `Cooldown` at line 342 |
| [Tweens](../time/tweens.md#tweens) | `Tween` at `src/world.rs` line 461; `Ease` at line 443; `Repeat` at line 463 |
| [Random numbers that repeat](../time/tweens.md#random-numbers-that-repeat) | `Rng` at `src/world.rs` line 602 |
| [Menus](../ui.md#menus) | `Menu` at `src/demo.rs` line 345; `MenuItem` at `src/lib.rs` line 501; `MenuChosen` at `src/demo.rs` line 343; `MenuChanged` at `src/lib.rs` line 614; `MenuBack` at line 616 |
| [Panels, bars and icons](../ui/hud.md#panels-bars-and-icons) | `NineSlice` at `src/demo.rs` line 351; `Bar::new` at `src/lib.rs` line 709 |
| [Anchors and the TV's safe area](../ui/hud.md#anchors-and-the-tvs-safe-area) | `Anchor` at `src/lib.rs` line 437; `SafeArea` at `src/demo.rs` line 341 |
| [Fades between screens](../ui/screens.md#fades-between-screens) | `Fade` at `src/demo.rs` line 534; `FadeCovered` at `src/lib.rs` line 672 |
| [Pause](../ui/screens.md#pause) | `Paused` at `src/demo.rs` line 323; `.pause` at `src/lib.rs` line 828 |
| [A text box that types](../ui/screens.md#a-text-box-that-types) | `TextBox` at `src/demo.rs` line 346; `TextBoxFinished` at `src/lib.rs` line 798 |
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

Passed on a console on 28 December 2026: 33 of 33 checks. One of them a PC cannot fail: that
the worst frame of play fits the 20 ms of a PAL frame. It was 15.6 ms, at the pond; in the
hamlet 9.1 ms, and 7.4 on average. (The day before, a frame of the hamlet had taken 24 ms.
Since then saves and settings are written in the background and the wait for the TV has
changed; which of the two did it was not looked into.) The program is 3,230 KiB of the 4,096 a
console program may take, which is why it uses `small_app()`.

## Files

`examples/gleamway/src/lib.rs` (the screens, the menus, the settings, the save),
`src/world.rs` (what happens in a level) and `src/demo.rs` (the script and the checks);
`make-art.py` writes the five pictures and the two tunes; `assets/` holds them beside
two levels with their collision, the character and three props; `Cargo.toml` names the
game's ID, `SLUS_990.30`, which is also the folder of its saves.

## See also

- [A whole small game](../showcase.md): this game as a list by feature.
- [Menus, HUDs and screens](../ui.md), [Fades, pause and a text box](../ui/screens.md),
  [Panels, bars and the TV's safe area](../ui/hud.md).
- [Levels and loading](../levels.md) and [the tour of `levels`](../levels/example.md),
  the small example of what `curtain` and `loading` do here.
- [Saves](../saves.md), [Sound and music](../audio.md), [Cameras](../camera.md),
  [Time, tweens and random numbers](../time.md), [Testing a game](../testing.md).
- [`scene`](scene.md) and [`hopper`](hopper.md): the examples its levels come from.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
