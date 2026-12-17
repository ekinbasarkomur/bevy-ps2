# Saves

```rust
app.insert_resource(Saves::new("SLUS_990.21", "Launch Counter"));

fn save(mut saves: ResMut<Saves>) {
    saves.store("progress", &[3, 1, 4]).unwrap();
    let back = saves.load("progress").unwrap();
}
```

A save is a name and some bytes. [`Saves`](reference.md#saves-1) is the one resource a
game inserts itself, because it needs to know which game it is.

| Platform | Where a save goes |
|---|---|
| PS2 | The memory card in slot 1, in the game's own folder (`mc0:/BASLUS-99021/` for the ID above), next to the two icon files the console's browser needs. With a loader's virtual memory card the same code writes to that |
| PC | `saves/<folder>/` in the folder the game runs in |
| Web | The browser's storage for the page (`localStorage`); it is there on the next visit, in the same browser |

`examples/saves` checks storing and loading; `examples/launches` is a small program
that uses them the way a game does.

## The game ID and the title

`Saves::new(game_id, title)`:

- `game_id` is the disc's ID in the form `SLUS_990.21`. The folder on the card is named
  after it, which is how the console matches saves to games. Homebrew made with this
  project uses the range `SLUS_990.xx`; give each of your games its own number, and use
  the same ID when you build its [disc image](disc-images.md).
- `title` is what the console's browser shows: up to 32 letters, digits and spaces.

The first `store` creates the folder with `icon.sys` and `icon.icn`. The icon is a small
gem made by the engine; your own icon is not supported yet.

## Laying out a save

There is no `serde` here, and none is needed: decide which bytes mean what and write
them. Start with a tag and a version, so that a later version of the game can tell an
old save from a damaged one (`examples/launches`):

```rust
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
struct Progress { launches: u32, presses: u32 }

impl Progress {
    /// "LC", a version, then the two numbers, low byte first.
    fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::from(*b"LC\x01");
        bytes.extend_from_slice(&self.launches.to_le_bytes());
        bytes.extend_from_slice(&self.presses.to_le_bytes());
        bytes
    }

    /// `None` for anything that is not a save this version wrote.
    fn from_bytes(bytes: &[u8]) -> Option<Progress> {
        let [b'L', b'C', 1, l0, l1, l2, l3, p0, p1, p2, p3] = *bytes else { return None };
        Some(Progress {
            launches: u32::from_le_bytes([l0, l1, l2, l3]),
            presses: u32::from_le_bytes([p0, p1, p2, p3]),
        })
    }
}
```

Treat what `load` returns as untrusted: a card can hold a save from another version, a
half-written one, or one somebody edited.

## Rules for a memory card

- **Writing is slow and the game stands still meanwhile.** A card stores some tens of
  kilobytes a second. Put "SAVING" on screen in the frame *before* the call to `store`
  (`examples/launches` waits one frame for that), and keep saves small.
- **Never switch the console off during a write**, and tell the player so.
- **A missing save is the normal first run**: `load` returns `SaveError::NotFound`.
- **No card is not a crash**: `store` returns `SaveError::NoCard` (no card, a full or
  unformatted one). Say so and carry on.
- **Names** are up to 31 letters, digits, `-` or `_`; anything else is
  `SaveError::BadName`.
- Save at moments the player expects (the end of a level), not every few seconds.

## What is verified, and what is not

`examples/saves` (7 checks) passes on a console, a PC and the web: a save is written to
a real memory card and read back byte for byte. Not checked yet, and on the
[roadmap](ROADMAP.md): how the save looks in the console's own browser, a loader's
virtual memory card, reporting free space, and writing without stopping the game.
