# How a game runs

When does my code run? In this engine a game is a set of small functions (*systems*),
and each is put in a *schedule*: a moment of the game. This chapter goes through those
moments one page at a time: what runs once at the start, what runs every frame and in
which order, what runs when the game goes from the title screen to play, and where the
engine's own work (the controller, movement, animation, collision, drawing) falls
between them.

Every page is built on one program, [`examples/lifecycle`](example.md): a tiny game
that writes down the order in which its own code runs, shows it on screen, and checks
it. The code on these pages is quoted from it (or from `examples/doors` and
`examples/workflow`), with the file and the lines above each block. The smallest
snippet of each page is quoted from `examples/lifecycle/tests/pages.rs`, a test file
that is compiled with the example, so nothing printed here was typed into a page alone.

```sh
./x pc lifecycle --run     # a window: Enter is START, Space is ✕, C is □, F is △
./x web lifecycle --run    # the same in a browser
./x pc lifecycle --test    # its 35 checks
```

![The example lifecycle on screen: on the left what ran in the last frame in which a state changed, on the right what ran in the frame before this one](../images/lifecycle-screen.png)

*`examples/lifecycle` after the third star. Left: the frame in which the game went from
playing to over, line by line. Right: the frame before this one.*

**You need** [Rust in brief](../rust-in-brief.md) and [Bevy in brief](../bevy-in-brief.md):
what an entity, a component, a system, a resource and a query are. That chapter also
has the short version of this one
([Schedules: when a system runs](../bevy-in-brief.md#schedules-when-a-system-runs)).

**Not run on a console yet.** The orders on these pages were checked on a PC and in a
browser, where `examples/lifecycle` passes its 35 checks; the example links for the
console (2304 KiB of the 4096 KiB a program may have). The game's code and Bevy's
scheduler are the same on all three, but nobody has watched it on a TV.

## The pages

Read them in order the first time; each one is short and stands alone afterwards.

| Page | The question it answers |
|---|---|
| [One frame, from start to end](overview.md) | In which order does everything run? What is the same as in Godot, and what is not? |
| [Startup systems](startup.md) | Where do I set things up once? What is not there yet at that moment? |
| [Update systems](update.md) | Where does the code of every frame go, and how do I say which system runs first? |
| [States](states.md) | How do I make a title screen, a game and a game-over screen, with code that runs when one begins and ends? |
| [Sub-states and pausing](pause.md) | How do I pause without ending the game? What stops and what goes on? |
| [Setup and teardown of one object](objects.md) | Where is `_ready` and `_exit_tree` for one enemy, one coin, one door? |
| [Messages and observers](messages.md) | How does one system tell another that something happened? In the same frame, or the next? |
| [Commands, and when changes apply](commands.md) | I spawned an entity. Why does my query not find it? |
| [The engine's place in the frame](engine.md) | When is the controller read, when do things move, when is the picture drawn, and where does my system go for each need? |
| [Time and the fixed frame](fixed-frame.md) | How long is a frame, what is `FixedUpdate`, what happens when a frame is slow or the game is paused? |
| [Levels in the cycle](levels.md) | When is a level there, and where do I put the code that runs once when it starts? |
| [Recipes](recipes.md) | Menu → game → pause → game over; once when a level starts; every N frames; only while something exists; next frame |
| [The `lifecycle` example](example.md) | How do I run the program all these pages quote, what does it check, and what can I change in it? |

## The one idea to keep

In Godot a script sits on a node, and the engine calls `_ready` and `_process` **on each
node**. Here there is **no code per object**. An object is only data: an entity with
components. A system is one function that runs once and goes over **every** entity that
has the components it asks for:

From `examples/lifecycle/tests/pages.rs`, lines 39-44:

```rust
/// Runs once a frame, for all coins at once: there is no `Coin::_process`.
fn fall(time: Res<Time>, mut coins: Query<(&Coin, &mut Transform)>) {
    for (coin, mut at) in &mut coins {
        at.translation.y -= coin.speed * time.delta_secs();
    }
}
```

So the question "when does this object's code run?" becomes two questions: **which
schedule is the system in** (these pages), and **which entities does its query find**
([Bevy in brief](../bevy-in-brief.md#systems-and-queries)).

## The words

| Word | Meaning |
|---|---|
| System | A function of the game that Bevy calls. Its parameters say what it reads and changes |
| Schedule | A list of systems that run together at one moment: `Startup`, `Update`, `OnEnter(Game::Playing)` |
| Frame | One picture on the TV: 1/50 s on a PAL console, 1/60 s on an NTSC one. Every schedule of the frame runs once in it (but `FixedUpdate`, see [its page](fixed-frame.md)) |
| State | A value that says which part of the game is on (title, playing, over), with schedules that run when it changes |
| Message | A note one system writes and others read |
| Command | A change to the world that a system asks for and Bevy carries out a moment later: spawn, despawn, insert |
| Job | A piece of the engine's own per-frame work (tweens, animation, cameras). Jobs run after the game's `Update` |

## See it in

- [`examples/lifecycle`](example.md): everything on these pages, with the order
  checked.
- [`examples/menu`](../../examples/menu/src/lib.rs): four screens as states, with the
  engine's menus.
- [`examples/doors`](../../examples/doors/src/lib.rs): a game state that follows level
  loading.
- [`examples/tweens`](../../examples/tweens/src/lib.rs): `FixedUpdate` at a rate of its
  own.

**Next:** this chapter says *when* code runs. [ECS and state machines](../ecs-and-state-machines.md)
says how to cut a game into components, systems and states, with a bot built in five
steps ([`examples/bot`](../../examples/bot/src/lib.rs)).
