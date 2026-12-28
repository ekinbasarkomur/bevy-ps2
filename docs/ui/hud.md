# Panels, bars and the TV's safe area

What stays on screen while the game plays: a framed panel, a health bar, an icon, a
score in a corner. This page covers panels, bars and icons, and how to pin things to a
corner or an edge so that no television cuts them off.

## Panels, bars and icons

The pieces of a HUD, and the boxes behind menus and text. A **panel** is a small picture
stretched to any size without its corners being stretched with it. A **bar** is a meter
that fills from the left. An **icon** is a sprite from a sheet, which needs nothing new.
All three need [`UiPlugin`](../ui.md#adding-the-plugin); without it a panel or a bar draws
nothing.

![The game of the screens example: a framed panel with a heart and a red bar at the top left, the score at the top right, a coin and FOUNDRY at the bottom left, a yellow square](../images/ui/hud.png)
*The HUD of `screens`: a panel with an icon and a health bar on it, a score, and a coin
with the level's name. No coordinate of it was worked out by hand.*

### A panel from a small picture

Draw a box of, say, 16 by 16 texels with a border (a **texel** is one pixel of a
texture). [`NineSlice`](../reference.md#nineslice) cuts it into three by three pieces,
draws the four corners as they are, stretches the four edges along their side and the
middle both ways:

```text
 picture, 16 x 16 texels              panel, 200 x 40 pixels
 +----+--------+----+                 +----+----------------------------+----+
 | c  |  edge  | c  |  4 texels       | c  |       edge, stretched      | c  |
 +----+--------+----+                 +----+----------------------------+----+
 |edge| middle |edge|       --->      |edge|     middle, stretched      |edge|
 +----+--------+----+                 +----+----------------------------+----+
 | c  |  edge  | c  |                 | c  |       edge, stretched      | c  |
 +----+--------+----+                 +----+----------------------------+----+
```

`screens` loads its one texture and describes the panel once:

From `examples/screens/src/lib.rs`, lines 353-361:

```rust
    let texture = display.load_texture(32, 16, &art());
    commands.insert_resource(Art {
        // The panel is the right half of the texture; its corners, 4 texels, are drawn
        // at twice their size.
        panel: NineSlice::new(texture, 4, Vec2::ZERO)
            .region((16, 0, 32, 16))
            .scale(2),
        icons: SpriteSheet::grid(texture, 8, 8, 2, 1),
    });
```

- `NineSlice::new(texture, 4, size)`: the texture, how many texels from each side are
  corner and edge (the **border**), and the size of the whole panel on screen in pixels.
  The size is zero here because every panel gets its own, just below.
- `.region((16, 0, 32, 16))` takes the picture from a part of a larger texture, as
  (left, top, right, bottom) in texels, so that panels and icons can share one. For a
  frame of a sheet, `sheet.region(n)` gives the four numbers.
- `.scale(2)` draws the corners and edges at twice their size, for pixel art that is
  doubled everywhere else. The corners are then 8 by 8 pixels on screen.

A panel is then one component on an entity. It is centred on the entity, like a sprite:

From `examples/screens/src/lib.rs`, lines 183-188:

```rust
    fn panel(&self, width: f32, height: f32) -> NineSlice {
        NineSlice {
            size: Vec2::new(width, height),
            ..self.panel
        }
    }
```

From `examples/screens/src/lib.rs`, lines 473-481:

```rust
    let panel = commands
        .spawn((
            InGame,
            HudPanel,
            art.panel(HUD.x, HUD.y),
            Anchor::TOP_LEFT,
            Transform::from_xyz(0.0, 0.0, 3.0),
        ))
        .id();
```

`size`, `tint` and `opacity` may change at any time; the panel is laid out again only
when the component changes. With a picture in a file, the texture comes from
`display.load_image_asset("panel.qoi")` instead ([Pictures](../2d/pictures.md)).

### A bar, and an icon beside it

Things *on* a panel are its children: their `Transform` is measured from the panel's
middle, and a small `z` puts them in front of it.

From `examples/screens/src/lib.rs`, lines 482-495:

```rust
    commands.spawn((
        Heart,
        art.icons.sprite(0, Vec2::splat(16.0)),
        Parallax::FIXED,
        Transform::from_xyz(-76.0, 0.0, 0.1),
        ChildOf(panel),
    ));
    commands.spawn((
        HealthBar,
        Bar::new(HEALTH_BAR, HEALTH, SPENT),
        Parallax::FIXED,
        Transform::from_xyz(HEALTH_AT, 0.0, 0.1),
        ChildOf(panel),
    ));
```

- `art.icons.sprite(0, Vec2::splat(16.0))` is frame 0 of the sheet as a sprite of 16
  pixels ([sprite sheets](../2d/sheets-and-tiles.md#sprite-sheets-and-animation)). That is
  all an icon is.
- `Bar::new(size, fill, back)` is a full bar: its size in pixels (140 by 12 here), the
  colour of the filled part and the colour of the empty part. It is centred on its
  entity too.
- `Parallax::FIXED` keeps a 2D thing still when the game moves the
  [2D camera](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax). The anchored
  panel has it by itself; its children are given it by hand.

The game writes the bar's `value`, from 0 (empty) to 1 (full):

From `examples/screens/src/lib.rs`, lines 787-792:

```rust
    // Only written when they differ: a write is what makes the plugin redraw them.
    if let Ok(mut bar) = bars.single_mut()
        && bar.value != round.health
    {
        bar.value = round.health;
    }
```

The bar fills in whole pixels: 0.8 of 140 pixels is 112 (`Bar::filled()` says how many).
A value below 0, above 1 or not a number is treated as 0, 1 and 0.

A bar has no frame of its own. For one, put it on a panel as above. To draw only the
filled part (over a picture of your own), set `back` to `None`.

### What they are made of

Panels and bars are ordinary sprites and rectangles: the plugin keeps nine sprites (for
a bar, two rectangles) as children of the entity (`lay_out` in
`crates/bevy_ps2/src/ui/panel.rs`). So they sort by `translation.z` like everything
else (a bar's fill is 0.01 in front of its back), they count in `FrameStats::sprites`
and `quads`, and despawning the entity removes them.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `NineSlice::new(texture, border, size)` | | `border`: texels from each side that are corner and edge; `size`: pixels on screen |
| `.scale(n)` | 1 | Screen pixels for a texel of the corners and edges; 0 counts as 1 |
| `.region((left, top, right, bottom))` | `None` (all) | The picture's part of a larger texture, in texels |
| `tint`, `opacity` | white, 255 | As for a sprite |
| `Bar::new(size, fill, back)` | | Size in pixels, the filled colour, the empty colour |
| `Bar::value`, `.value(v)` | 1.0 | 0 to 1. Write it only when it differs: a write lays the bar out again |
| `Bar::back` | `Some(back)` | `None` draws only the filled part |
| `sheet.sprite(n, size)` | | An icon: an ordinary sprite from a sheet |

### Try changing

In `examples/screens/src/lib.rs`; `./x pc screens --test` after each.

| Change | What you see | What the checks report |
|---|---|---|
| `.scale(2)` → `.scale(1)` (`.scale(0)` does the same: `slices` in `crates/bevy_ps2/src/ui/panel.rs`) | Every panel's border is half as thick: one screen pixel a texel (the second picture below) | "nine-slice: each corner shows its own corner of the picture" and "nine-slice: the edge between two corners is stretched, the middle filled" fail |
| `NineSlice::new(texture, 4, Vec2::ZERO)` → `NineSlice::new(texture, 0, Vec2::ZERO)` | No corners and no edges are kept: the whole picture is stretched as one piece, so the rim is thick at the sides and thin at the top and bottom (the third picture below) | The same two fail |
| `Bar::new(HEALTH_BAR, HEALTH, SPENT)` → `Bar { back: None, ..Bar::new(HEALTH_BAR, HEALTH, SPENT) }` | The lost part of the health is not drawn: the panel shows through where it was dark red | "the bar is filled as far as the health says, to the pixel" fails |
| In `play`: `bar.value = round.health;` → `bar.value = round.health * 2.0;` | The bar stays full until the health is under a half: a value above 1 counts as 1 (`filled` in `crates/bevy_ps2/src/ui/panel.rs`) | "the bar is filled as far as the health says, to the pixel" fails: it wants 112 pixels at a health of 0.8 (the check in `checks`) |
| In `play`: remove `&& bar.value != round.health` | Nothing. The bar is written every frame, so the plugin lays its two rectangles out again every frame | All 19 checks still pass |

![The HUD's panel as it is: a dark rim and a golden line, two pixels each](../images/ui/hud.png)
![The same with scale 1: the border is half as thick](../images/ui/hud-scale-1.png)
![The same with a border of 0: thick golden ends, thin top and bottom](../images/ui/hud-border-0.png)
*The HUD as it is, with `.scale(1)`, and with a border of 0 texels.*

### Common mistakes

- **The border looks smeared or too thick**: `border` does not match the picture. It
  is the number of texels of the picture that are corner, not pixels on screen.
- **A thin border on a doubled game**: use `.scale(2)`; the border is drawn at one
  screen pixel a texel otherwise.
- **The bar is behind its panel**: both are at the same `z`. Give the bar (a child) a
  small `z` of its own, such as 0.1.
- **Things on a panel slide when the 2D camera moves**: children of an anchored panel
  do not get `Parallax::FIXED` by themselves; panels and bars pass theirs on to their
  own pieces only.
- **A panel smaller than two corners**: it is drawn with smaller corners, not with
  overlapping ones (`slices` in `crates/bevy_ps2/src/ui/panel.rs`).

### Used in

Every example in which `NineSlice` or `Bar::new` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `NineSlice` at `examples/gleamway/src/demo.rs` line 351; `Bar::new` at `examples/gleamway/src/lib.rs` line 709 | The HUD's panel with a count and a bar on it, the boxes behind the options, the pause menu and the text, and the bar of the loading screen |
| [`screens`](screens.md#the-screens-example) | `NineSlice` at `examples/screens/src/lib.rs` line 177; `Bar::new` at line 491 | One panel picture used four times (HUD, level list, pause, text box), and a health bar that loses a tenth every half second |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Bar::new` at `examples/thicket/src/lib.rs` line 168 | The gardener's health, written only when it changes |

### What it costs

- Console status: **passed on a console**, in `screens` (27 December 2026). Whether a stretched
  edge shows a seam on the real chip is one of the things still to look at
  (`console-todo/ui.md`).
- A panel is nine child sprites and a bar two child rectangles, set again only when the
  component changes.
- A bar is horizontal and fills from the left. A `NineSlice` cannot be filled part of
  the way.

## Anchors and the TV's safe area

A place for a thing "in the top right corner" that is right on every television. Two
facts make a fixed coordinate wrong:

- The screen is 640 pixels wide and 512 high on a PAL console but 448 high on an NTSC
  one, with (0, 0) at its centre. A score at `y = 240` is off the top of an NTSC
  picture.
- A television with a picture tube does not show all of the picture: the outermost
  part is hidden behind the edge of the tube (**overscan**), more on some sets than on
  others. A score right in the corner is cut off.

An [`Anchor`](../reference.md#anchor) says where a thing belongs and the plugin puts it
there every frame, inside the **safe area**: the part of the picture nearly every set
shows.

```text
 +--------------------------------------------------+  the picture: 640 x 512 (PAL)
 |  24 pixels                                       |
 |   +------------------------------------------+   |
 |   | TOP_LEFT         TOP           TOP_RIGHT |   |
 |   |                                          |   |
 |32 | LEFT            CENTRE             RIGHT |32 |  the safe area: 576 x 464
 |   |                                          |   |
 |   | BOTTOM_LEFT     BOTTOM      BOTTOM_RIGHT |   |
 |   +------------------------------------------+   |
 |  24 pixels                                       |
 +--------------------------------------------------+
```

### A score in a corner

From `examples/screens/src/lib.rs`, lines 497-509:

```rust
    commands.spawn((
        InGame,
        Score,
        Text::new("0", 2, INK),
        TextStyle {
            align: Align::Right,
            valign: VAlign::Top,
            shadow: Some(Color(0, 0, 0)),
            ..TextStyle::default()
        },
        Anchor::TOP_RIGHT,
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
```

- `Anchor::TOP_RIGHT` is one of nine places: `TOP_LEFT`, `TOP`, `TOP_RIGHT`, `LEFT`,
  `CENTRE`, `RIGHT`, `BOTTOM_LEFT`, `BOTTOM`, `BOTTOM_RIGHT`.
- **The entity's edge is lined up, not its middle.** A rectangle, sprite, panel, bar or
  text at `TOP_RIGHT` has its top right corner in the safe area's top right corner,
  whatever its size. So the score ends at the corner however many digits it has.
- The `TextStyle` says which point of the text is the entity: here its top right
  corner, so the entity itself does not move as the score grows.
- The plugin sets the `Transform`'s x and y every frame and leaves z, the layer, to
  you: the `3.0` here is kept, the two zeros are overwritten.

`.offset(x, y)` moves a thing from its place, +x right and +y up as everywhere. The
headings and the level's name in `screens` use it:

From `examples/screens/src/lib.rs`, lines 370-376:

```rust
fn heading(words: &str) -> impl Bundle {
    (
        Text::new(words, 4, TITLE),
        Anchor::TOP.offset(0.0, -70.0),
        Transform::from_xyz(0.0, 0.0, 6.0),
    )
}
```

From `examples/screens/src/lib.rs`, lines 511-527:

```rust
    commands.spawn((
        InGame,
        art.icons.sprite(1, Vec2::splat(16.0)),
        Anchor::BOTTOM_LEFT,
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
    commands.spawn((
        InGame,
        Text::new(LEVELS[settings.level], 2, INK),
        TextStyle {
            align: Align::Left,
            valign: VAlign::Bottom,
            ..TextStyle::default()
        },
        Anchor::BOTTOM_LEFT.offset(24.0, 0.0),
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
```

The heading's top edge is 70 pixels under the top of the safe area. The coin's bottom
left corner is in the bottom left corner, and the name starts 24 pixels to its right.

### What an anchor lines up, and what it does not

- An entity that draws nothing itself (a `Menu`, an empty parent) is a point: the point
  goes to the anchor's place. That is why the menus of `screens` sit at
  `Anchor::CENTRE` with their first item there.
- `.edge()` measures from the real edge of the picture instead of the safe area: for a
  background, or a bar across the whole screen.
- An anchored entity ignores the 2D camera: `Parallax::FIXED` is added with the
  `Anchor`.
- **Anchors are for entities without a parent.** Things on an anchored panel are its
  children, placed from the panel's middle, as the heart and the bar above.
- Nothing is clipped to the safe area: it only says where anchors are. Backgrounds
  should fill the whole screen.

### The safe area

The safe area is the resource `SafeArea { x, y }`: the pixels to keep clear at the left
and at the right, and at the top and at the bottom. The default is 32 and 24, a
twentieth of the picture on each side, which nearly every tube television shows
(broadcasters call it *action safe*). Twice that, 64 and 48 (*title safe*), is the
cautious choice for text that must be read on every set. A flat screen shows
everything, so 0 would do there.

A game can offer it as an option: set the resource (`*safe = SafeArea { x: 64.0, y:
48.0 }` in a system with `ResMut<SafeArea>`, or `.insert_resource(..)` after the
plugins) and everything anchored moves at once. No example changes it; the picture
below is `screens` with that one line added.

![The HUD of the screens example as it is](../images/ui/hud.png)
![The same HUD with a safe area of 64 and 48: the panel, the score and the level name are further from the edges](../images/ui/hud-safe-64.png)
*The same frame with the default safe area (above) and with `SafeArea { x: 64.0, y:
48.0 }` (below). The game did not change; only the anchors' places did.*

On a wide screen ([`Aspect::Wide`](../display.md#a-wide-screen)) the frame buffer is the
same 640 pixels across, so anchors and the safe area work unchanged: a corner is still
a corner. What is anchored looks a third wider there, as everything 2D does.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Anchor::TOP_LEFT` … `BOTTOM_RIGHT` | | The nine places; or `Anchor::new(Align, VAlign)` |
| `.offset(x, y)` | (0, 0) | Pixels from there, +x right and +y up |
| `.edge()` | inside the safe area | Measures from the real edge of the picture |
| `SafeArea { x, y }` | 32 and 24 | Pixels kept clear at the left and right, and at the top and bottom |

### Try changing

In `examples/screens/src/lib.rs`; `./x pc screens --test` after each.

| Change | What you see | What the checks report |
|---|---|---|
| After `.init_resource::<Leaving>()` add `.insert_resource(SafeArea { x: 64.0, y: 48.0 })` | Everything anchored moves in from the edges: headings, hints and the whole HUD (the pictures above) | All 19 checks still pass: they work the corners out from `SafeArea` |
| The HUD's panel: `Anchor::TOP_LEFT` → `Anchor::TOP_LEFT.edge()` | The panel is in the very corner of the picture, where a tube television would cut it | "the panel is in the top left corner of the safe area" fails |
| The heart: `Parallax::FIXED` → `Anchor::TOP_LEFT` (an anchor on a child) | The heart is gone from the panel. The anchor writes a place on the screen into a `Transform` that is measured from the panel, which puts it far outside the picture | "the icon is a frame of the sheet" fails |
| The score: `align: Align::Right` → `align: Align::Centre` | Nothing: the anchor still lines up the text's right edge. The entity's point is now the middle of the text (`place` and `text_reach` in `crates/bevy_ps2/src/ui/anchor.rs`) | "the score ends in the top right corner of the safe area" fails: it looks at the `Transform`, which is no longer the corner |
| Run the checks on an NTSC picture: `PS2_REGION=ntsc ./x pc screens --test` | The picture is 448 pixels high, not 512, and every anchored thing is still in its corner | All 19 checks still pass |
| The level's name: `Anchor::BOTTOM_LEFT.offset(24.0, 0.0)` → `Anchor::BOTTOM_LEFT` | The name starts in the corner itself, on top of the coin's place: two anchored things at one place do not make room for each other (`place` in `crates/bevy_ps2/src/ui/anchor.rs` looks at one entity at a time) | No check looks at the name (`checks` reads the panel and the score only) |

### Common mistakes

- **An anchored thing is not where its `Transform` says**: the plugin overwrites x and
  y every frame. Move it with `.offset(..)`.
- **A thing on a panel flies off the screen**: it is a child with an `Anchor`. A
  child's `Transform` is measured from its parent, and the anchor writes screen
  coordinates into it. Take the `Anchor` off the child.
- **The HUD is cut off on an old television**: it is placed with fixed coordinates, or
  with `.edge()`. Use anchors inside the safe area.
- **A background leaves a band at the edge**: it is anchored inside the safe area. Use
  `.edge()` or no anchor.
- **An offset moves the thing off the screen**: +y is up. At `TOP` a thing is moved
  down with a negative y, at `BOTTOM` up with a positive one.

### Used in

Every example in which `Anchor` or `SafeArea` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Anchor` at `examples/gleamway/src/lib.rs` line 437; `SafeArea` at `examples/gleamway/src/demo.rs` line 341 | Every menu, panel, HUD part, the loading screen and the text box of a whole game are anchored; its checks read `SafeArea` to say where the HUD must be |
| [`screens`](screens.md#the-screens-example) | `Anchor` at `examples/screens/src/lib.rs` line 373; `SafeArea` at line 895 | Headings at the top, hints at the bottom, menus at the centre, and a HUD in three corners; the checks work the corners out from `SafeArea` |

### What it costs

- Console status: **passed on a console**, in `screens` (27 December 2026). Whether 32 and 24
  suit real tube televisions is still to be looked at on one (`console-todo/ui.md`).
- A few instructions per anchored entity per frame, and for a text its width is
  measured each frame (an estimate, not measured).
- An `Anchor` on a child entity is not supported.
