# The example of this chapter

Every page of [How a game runs](README.md) quotes one program. This page is about the
program itself: how to run it, how to read its source, what its checks prove, and what
to change in it to see for yourself.

## The `lifecycle` example

### What it shows

How a game's code runs, shown by the game itself. It is a tiny game with states (title,
playing, paused as a sub-state, over) in which every system, state schedule, hook and
observer writes one line when it runs. So the list of a frame's lines **is** the order
in which things ran in that frame. The screen shows two of those lists: on the left the
last frame in which a state changed, on the right the frame before this one. The checks
compare the lists of chosen frames with what they must be, line by line.

![The example lifecycle after the third star: the word OVER, on the left the lines of frame 61 in which the game went from playing to over, on the right the lines of an ordinary frame](../images/examples/lifecycle.png)
*`lifecycle` after the third star. Left: frame 61, in which a state changed. Right: the
frame before this one. (The same picture at full size is at the top of
[the chapter](README.md).)*

There is little to look at and much to read: the game is three stars to catch and a
square that slides along the bottom. That is on purpose. Nothing in it is there for the
game; everything is there to be put in a known place of the frame.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc lifecycle --run` |
| In a browser | `./x web lifecycle --run` |
| On a console | `./x ps2 lifecycle --release --run` |
| Its checks | `./x pc lifecycle --test`, `./x web lifecycle --test`, `./x ps2 lifecycle --release --test` |

### Controls

| Controller | Keyboard | What it does |
|---|---|---|
| START | Enter | On the title: begin. In the game: pause, resume. On the last screen: back to the title |
| ✕ | Space | In the game: catch a star. The third ends the game |
| □ | C | On the title: ask for the state the game is already in, with `set` (the title is left and entered again) |
| △ | F | On the title: the same with `set_if_different` (nothing happens) |

In the PC's window and on the web page the game is yours from the first frame, and the
checks do not run. F1 (or "Play by itself" on the page) starts it again with a
recording that presses the buttons for the first 80 frames; in a test and on a console
the recording always plays. Watch the left list after each press: it keeps the last
frame in which a state changed until the next one.

### Its assets

None: everything is made in code. The texts use the engine's built-in font, the stars
and the square are `Quad`s.

### A tour of the source

One file, `examples/lifecycle/src/lib.rs`, in the order it is written.

**The states and the sets** come first (lines 89 to 136): `Game`, its sub-state `Play`,
the computed state `Menus`, and the three steps of `Update`, `Order`. They are quoted
and explained in [States](states.md), [Sub-states and pausing](pause.md) and
[Update systems](update.md).

**The log** is the heart of the example. It is a resource with room for every line, so
that nothing is allocated while the game runs, and one method that every system calls
first:

From `examples/lifecycle/src/lib.rs`, lines 238-246:

```rust
    /// Writes down that something ran.
    fn note(&mut self, what: &'static str) {
        if self.now.len() < self.now.capacity() {
            self.now.push(what);
        }
        if self.frame < CHECK_FRAME && self.kept.len() < self.kept.capacity() {
            self.kept.push((self.frame, what));
        }
    }
```

`now` is the frame being worked on, for the screen; `kept` is every line of the first
80 frames with its frame number, for the checks. A second resource, `Facts`, holds the
numbers that are not an order: how far `Time` moved in each frame, where the square was,
in which frames the timer rang.

**The `App`** says in which schedule everything goes. Its first part makes the
resources and the states; why here and not in `Startup` is the trap of
[Startup systems](startup.md#what-is-not-there-yet):

From `examples/lifecycle/src/lib.rs`, lines 327-348:

```rust
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        // Resources that state schedules use are made here, not in `Startup`: the first
        // state's `OnEnter` runs before `Startup`.
        .insert_resource(ClearColor(PAPER))
        .insert_resource(Log::new())
        .insert_resource(Facts::default())
        .insert_resource(Score::default())
        .insert_resource(HalfSecond(Timer::new(
            Duration::from_millis(500),
            TimerMode::Repeating,
        )))
        .init_state::<Game>()
        .add_sub_state::<Play>()
        .add_computed_state::<Menus>()
        .add_message::<Caught>()
        .add_message::<Whisper>()
        .add_observer(star_arrived)
        .add_observer(cheer)
        // Once, before the first frame.
        .add_systems(PreStartup, says("PreStartup"))
        .add_systems(Startup, (load, build).chain())
        .add_systems(PostStartup, ready)
```

Then one `add_systems` for each state schedule (lines 350 to 382), and the systems of
every frame. This is the part to keep open while reading the other pages, because it is
the whole plan of the frame in thirty lines:

From `examples/lifecycle/src/lib.rs`, lines 401-425:

```rust
        .add_systems(
            Update,
            (
                always.before(Order::Input),
                menus
                    .after(always)
                    .before(Order::Input)
                    .run_if(in_state(Menus)),
                // No order between these two: Bevy may run either first.
                (left, right).run_if(in_state(Game::Title)),
                (early_reader, press).chain().in_set(Order::Input),
                (
                    count,
                    welcome,
                    twinkle.run_if(any_with_component::<Star>),
                    half_seconds,
                )
                    .chain()
                    .in_set(Order::Rules),
                ear.in_set(Order::Rules),
                (hits, farewell, late_reader, watch, hud)
                    .chain()
                    .in_set(Order::Show),
            ),
        )
```

Where each of these systems is explained:

| Systems | In | Page |
|---|---|---|
| `load`, `build`, `ready`, `open_title` | `Startup` and around it | [Startup systems](startup.md) |
| `always`, `left`, `right`, the sets `Order` | `Update` | [Update systems](update.md) |
| `menus`, `start_round`, `end_round`, `open_over` | `Update`, `OnEnter`, `OnExit` | [States](states.md) |
| `pause_button`, `pause_clock`, `resume_clock`, `ear` | `PreUpdate`, `OnEnter`, `OnExit`, `Update` | [Sub-states and pausing](pause.md) |
| `star_added`, `star_removed`, `star_arrived`, `welcome`, `farewell` | hooks, an observer, `Update` | [Setup and teardown of one object](objects.md) |
| `press`, `count`, `early_reader`, `late_reader`, `cheer`, `hits` | `Update`, an observer | [Messages and observers](messages.md), [Commands](commands.md) |
| `watch`, `after_transforms`, `before_jobs`, `follow_mover`, `hits_now`, `pad_early`, `pad_read`, `count_drawn`, `end_frame` | `Update`, `PostUpdate`, `First`, `Last` | [The engine's place in the frame](engine.md) |
| `fixed`, `half_seconds` | `FixedUpdate`, `Update` | [Time and the fixed frame](fixed-frame.md) |

**Schedules that only need a line** get a system made on the spot. `says` returns a
closure that is a system; `marks` does the same for a state's schedule, which also
tells the screen that this frame is one to keep on the left:

From `examples/lifecycle/src/lib.rs`, lines 454-462:

```rust
/// A system that only writes its name down.
fn says(what: &'static str) -> impl Fn(ResMut<Log>) {
    move |mut log: ResMut<Log>| log.note(what)
}

/// The same for a schedule of a state.
fn marks(what: &'static str) -> impl Fn(ResMut<Log>) {
    move |mut log: ResMut<Log>| log.state(what)
}
```

**The part that plays by itself** is a list of frames and buttons, turned into a
`Recording` that the engine plays on the first controller port
([Recorded input](../input/more.md#recorded-input-and-games-that-play-by-themselves)). `load` starts it when the program was asked to
play by itself (`bevy_ps2::self_play()`):

From `examples/lifecycle/src/lib.rs`, lines 527-546:

```rust
fn script() -> Recording {
    use GamepadButton::{North, South, Start, West};
    let presses = [
        (4, North),  // the same state again, with `set_if_different`
        (6, West),   // the same state again, with `set`
        (10, Start), // begin
        (20, South), // a star
        (30, Start), // pause
        (40, Start), // resume
        (50, South),
        (60, South), // the third star: over
        (70, Start), // back to the title
    ];
    let mut recording = Recording::new();
    for (frame, button) in presses {
        let gap = frame - recording.frames();
        recording = recording.wait(gap).hold(button, 1);
    }
    recording.wait(1)
}
```

These nine presses are the frame numbers of the whole chapter: "the star of frame 20",
"the pause of frame 30". Each button is held for one frame, so `just_pressed` is true
once.

**The end of a frame** is the last system of `Last`, ordered after the engine has shown
the picture. It turns the page of the log:

From `examples/lifecycle/src/lib.rs`, lines 1014-1023:

```rust
    let log = &mut *log;
    core::mem::swap(&mut log.now, &mut log.last);
    log.now.clear();
    if log.changed {
        log.change.clone_from(&log.last);
        log.change_frame = log.frame;
        log.changed = false;
    }
    log.redraw = true;
    log.frame += 1;
```

The frame that is over becomes `last` (the right-hand list); if a state schedule ran in
it, it is also copied to `change` (the left-hand list). `hud`, the last system of the
set `Order::Show`, writes both lists into the 59 texts that `build` spawned, and only
when `redraw` says they changed.

**The checks** run once, in `First` of frame 80, and only when the program plays by
itself. One helper compares a frame with a list and prints the frame when it differs,
which is what you read when a change of yours makes a check fail:

From `examples/lifecycle/src/lib.rs`, lines 1095-1105:

```rust
/// Prints a frame's list when it is not the expected one, and says whether it was.
fn frame_is(log: &Log, frame: u32, expected: &[&str]) -> bool {
    let same = log.of(frame).eq(expected.iter().copied());
    if !same {
        println!("frame {frame} ran:");
        for line in log.of(frame) {
            println!("    {line:?},");
        }
    }
    same
}
```

### What it checks

35 checks in its source (`./x pc lifecycle --test` runs them and prints each with `ok`
or `FAIL`). By what they prove:

**The order of a frame** (2): "the first frame: the first state is entered, then the
startup schedules, then a whole frame" and "a frame in which nothing happens: the
schedules in order, with FixedUpdate before Update". They are the two lists of
[One frame, from start to end](overview.md#what-runs-when).

**States** (6): "set_if_different with the state the game is in changes nothing"; "set
with the state the game is in leaves it and enters it again, the frame after"; "a
button is down for one frame, and a state asked for in Update is not there yet"; "the
frame after: exits from the leaf up, the transition, enters from the root down, then
Update in the new state"; "the third star asks for Game::Over in Update, and the frame
goes on as it was"; "from Over to Title the computed state Menus stays: it is neither
left nor entered". Together: a state changes between `PreUpdate` and `Update` of the
next frame, exits before enters, and never in the middle of `Update`.

**One object, messages and commands** (5): "a star: its hook and its observer run when
the commands are carried out, between the sets; the message is read in the same frame
by the system after"; "the frame after: the system before the writer reads the message
and sees the star; the engine's overlap message arrives"; "press could not see the star
it asked for: its query counted 0, 1 and 2"; "the frame after: the sub-state exits
first, the stars go with Game::Playing before anything is entered, and Update finds them
removed"; "a reader that first read when the game was over got only the last frame's
message, 1 of 3".

**Pausing** (6): "a pause asked for in PreUpdate is there in the same frame: the sets
Input and Rules do not run"; "while paused: no FixedUpdate, no Input, no Rules; the rest
goes on"; "resuming: the sets run again in the frame START is pressed; nothing of
Game::Playing was entered again"; "the pause left Game::Playing alone: the star and the
mover were still there"; "paused: Time stands still from the frame after the pause to
the frame of the resume, Time<Real> goes on"; "paused: a message is still dropped after
two frames; the rules hear only the one of the frame before the resume".

**Time** (3): "Time has not moved in the first frame, and moves one TV frame in every
frame after"; "the game's own timer rang after each half second of game time, pause not
counted"; "FixedUpdate ran once in every frame in which Time moved, and in no other".
These hold at 50 Hz and at 60 Hz: the expected frame of the ring is worked out from the
length of a frame.

**The engine's place** (11): "Startup found no Gamepad; the first Update found the one
the engine made in First"; "the tween moved the square after Update: Update saw the
place of the frame before"; "after transforms, the GlobalTransform is this frame's";
"Rotate runs before tweens whichever came first: the tween's rotation stood in every
frame"; "and Rotate did run: the entity with only a Rotate turned"; "what a state's
OnEnter spawns is drawn in that frame: no quad before frame 11, one in it"; and one for
each name of `Ps2Systems`: "after Ps2Systems::ReadInput a press is seen in its frame,
before it a frame late"; "before Ps2Systems::Jobs the square is where Update saw it"; "a
follower placed after Ps2Systems::Jobs is on the square in every frame, not one behind";
"after Ps2Systems::LateJobs the overlap of frame 20 is read in frame 20"; "after
Ps2Systems::Draw the frame's quads are counted; after Ps2Systems::Present it is shown".

**The example itself** (2): "two systems without an order both ran in every frame of
the title" (it prints how often each ran first, and does not check that: Bevy may
choose) and "every line fits a column of the screen".

### Ideas to change

Each page of the chapter has a "Try changing" table of edits to this example; these are
about the example as a program.

| Change | What happens |
|---|---|
| The sets `(Order::Input, Order::Rules)` without `.run_if(in_state(Play::Running))` | The rules run on the title, in the pause and at the end too: a press meant for the menu counts in the game as well, and the lists of most frames are other ones. 11 checks fail |
| The stars without `DespawnOnExit(Game::Playing)` | They are still on the screen, and counted, after the round. 1 check fails |
| In `always`: `log.frame == 33 \|\| log.frame == 39` → `3` and `9` | The whispers are written on the title, where the system that hears them does not run: nobody hears either. 1 check fails |
| Run it with `PS2_CLOCK=real ./x pc lifecycle --release --test` | The clock of the machine in place of one TV frame a frame: every check that counts seconds in frames fails, which is why the example asks for the frame clock. 7 checks fail |
| In `half_seconds`: `half.0.tick(time.delta()).just_finished()` → `half.0.just_finished()` | A `Timer` nobody ticks never rings. 1 check fails |

When a check fails, read the lines under "frame N ran:" that the program prints: they
are the frame as your change made it, ready to compare with the list in the source.
Put the file back with `git checkout examples/lifecycle`.

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 584 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 498; `TextStyle` at line 499; `Align` at line 500; `VAlign` at line 501 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 327 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Rotate` at `src/lib.rs` line 841 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 597; `OverlapStarted` at line 878 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `OverlapStarted` at `src/lib.rs` line 878 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 644 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 323 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 324 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 465; `GamepadButton` at line 465 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 488 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 527; `self_play` at line 487 |
| [Switching and unloading levels](../levels.md#switching-and-unloading-levels) | `Levels` at `tests/pages.rs` line 256 |
| [Level flow by components and messages](../levels/flow.md#level-flow-by-components-and-messages) | `LevelLoaded` at `tests/pages.rs` line 261; `LevelFlowPlugin` at line 250 |
| [Commands, and when changes apply](commands.md) | `commands.trigger` at `src/lib.rs` line 837 |
| [The engine's place in the frame](engine.md) | `Ps2Systems` at `src/lib.rs` line 389; `TransformSystems` at line 428; `PostUpdate` at line 427 |
| [Time and the fixed frame](fixed-frame.md) | `FixedUpdate` at `src/lib.rs` line 394; `Timer` at line 195 |
| [Messages and observers](messages.md) | `add_message` at `src/lib.rs` line 341; `MessageWriter` at line 708; `commands.trigger` at line 837 |
| [Setup and teardown of one object](objects.md) | `on_add` at `src/lib.rs` line 143; `on_remove` at line 143; `add_observer` at line 343; `Added` at line 772; `RemovedComponents` at line 886 |
| [Sub-states and pausing](pause.md) | `SubStates` at `src/lib.rs` line 102; `ComputedStates` at line 115; `Virtual` at line 625 |
| [States](states.md) | `OnEnter` at `src/lib.rs` line 350; `OnExit` at line 351; `NextState` at line 671; `DespawnOnExit` at line 560 |
| [Update systems](update.md) | `configure_sets` at `src/lib.rs` line 396; `SystemSet` at line 128; `run_if` at line 399 |
| [Health and damage](../rules/health.md#health-and-damage) | `Health` at `tests/pages.rs` line 172 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 1113 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Timer` at `src/lib.rs` line 195 |
| [Fixed steps](../time.md#fixed-steps) | `FixedUpdate` at `src/lib.rs` line 394 |
| [Tweens](../time/tweens.md#tweens) | `Tween` at `src/lib.rs` line 589; `Repeat` at line 589 |
| [Pause](../ui/screens.md#pause) | `Paused` at `src/lib.rs` line 107; `.pause` at line 627 |
| [The order things happen in](../workflow/kinds.md#the-order-things-happen-in) | `LevelLoaded` at `tests/pages.rs` line 261 |

- **Engine types:** [`Align`](../reference.md#align), [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock), [`Collider`](../reference.md#collider), [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers), [`DisplaySettings`](../reference.md#displaysettings), [`FrameStats`](../reference.md#framestats), [`OverlapStarted`](../reference.md#overlapstarted), [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin), [`Ps2Systems`](../reference.md#ps2systems), [`Quad`](../reference.md#quad), [`Recording`](../reference.md#recording), [`Repeat`](../reference.md#repeat), [`Rotate`](../reference.md#rotate), [`Text`](../reference.md#text), [`TextStyle`](../reference.md#textstyle), [`Tween`](../reference.md#tween), [`VAlign`](../reference.md#valign). Crates: `ps2-rt`, `bevy_ps2`, and Bevy's `bevy_state` for the states.

### Console status

Not run on a console yet. It links for the console with no forbidden instructions, at
2304 KiB of the 4096 KiB a program may have (`console-todo/lifecycle.md` lists what is
to be watched on a real one). The orders on these pages were checked on a PC and in a
browser; the game's code and Bevy's scheduler are the same on all three.

### Files

- `examples/lifecycle/src/lib.rs`: the program.
- `examples/lifecycle/tests/pages.rs`: the smallest snippet of each page of this
  chapter, compiled, and a test that fails when a page prints Rust that is in neither
  file (`cargo test -p lifecycle --test pages`).

### See also

- [`doors`](../../examples/doors/src/lib.rs): the same idea of a state machine, moved
  by level loading ([Levels in the cycle](levels.md)).
- [`menu`](../ui.md#the-menu-example) and [`screens`](../ui/screens.md#the-screens-example):
  states with the engine's menus, fades and a pause screen.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.
