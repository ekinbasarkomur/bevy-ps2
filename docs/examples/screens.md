# `screens`

Category: [Examples](README.md) › UI

## What it shows

The menu and HUD kit (`UiPlugin`): a title menu, options with a toggle, a slider and a
scrolling list, a HUD anchored inside the safe area with a panel and a health bar, pause,
a text box that types, and fades between screens.

## Picture

![The example screens on screen](../images/examples/screens.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc screens --run` |
| In a browser | `./x web screens --run` |
| On a console | `./x ps2 screens --release --run` |
| Its checks | `./x pc screens --test`, `./x web screens --test`, `./x ps2 screens --release --test` |

## Controls

D-pad or left stick: move and change values. Cross: confirm, and in the game open the text
box. Triangle or Circle: back. START: pause. In a test and on a console a recording plays
the first seconds.

## What it checks

19 checks in a run on a PC (`./x pc screens --test`); the program prints each with `ok` or
`FAIL`:

- the script passed through every screen in order
- every choice, change and step back was reported, in order
- the toggle, the slider and the list set the options
- a held direction repeated after a delay: three steps in 0.6 s
- the list scrolled to keep the focus in view: three of eight levels shown
- it ends on the title screen with the focus on PLAY
- a closed screen, the game and the fade leave nothing behind
- the game stood still while it was paused, and its clock too
- the panel is in the top left corner of the safe area
- the score ends in the top right corner of the safe area
- nine-slice: the four corner texels are empty
- nine-slice: each corner shows its own corner of the picture
- nine-slice: the edge between two corners is stretched, the middle filled
- the bar is filled as far as the health says, to the pixel
- the icon is a frame of the sheet
- the fade covered the whole screen in its colour, twice
- the screen was swapped only once it was covered
- the text box broke the text into two pages of three lines
- it typed letter by letter, and the prompt blinked while the page waited

The source has 20 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 267 |
| [A scrolling 2D camera and parallax](../features/camera-2d.md) | `Parallax` at `src/lib.rs` line 485 |
| [Fades between screens](../features/fades.md) | `Fade` at `src/lib.rs` line 620; `FadeCovered` at line 700; `FadeFinished` at line 701 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 816 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 770; `GamepadButton` at line 310 |
| [Menus](../features/menus.md) | `Menu` at `src/lib.rs` line 390; `MenuItem` at line 392; `MenuChosen` at line 611; `MenuChanged` at line 612; `MenuBack` at line 613 |
| [Panels, bars and icons](../features/panels-and-bars.md) | `NineSlice` at `src/lib.rs` line 177; `Bar` at line 491 |
| [Pause](../features/pause.md) | `Paused` at `src/lib.rs` line 142; `.pause` at line 540 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 465 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/lib.rs` line 310; `self_play` at line 279 |
| [Anchors and the TV's safe area](../features/safe-area.md) | `Anchor` at `src/lib.rs` line 373; `SafeArea` at line 895 |
| [A second controller](../features/second-controller.md) | `Port` at `src/lib.rs` line 365 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 907 |
| [Sprite sheets and animation](../features/sprite-animation.md) | `SpriteSheet` at `src/lib.rs` line 178 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 372; `TextStyle` at line 501; `Align` at line 502; `VAlign` at line 503 |
| [A text box that types](../features/text-box.md) | `TextBox` at `src/lib.rs` line 587; `TextBoxFinished` at line 734 |
| [Tile maps](../features/tile-maps.md) | `SpriteSheet` at `src/lib.rs` line 178 |
- **Engine types:** [`Align`](../reference.md#align), [`Anchor`](../reference.md#anchor),
  [`Bar`](../reference.md#bar), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`Fade`](../reference.md#fade),
  [`FadeCovered`](../reference.md#fadecovered),
  [`FadeFinished`](../reference.md#fadefinished),
  [`FrameStats`](../reference.md#framestats), [`Menu`](../reference.md#menu),
  [`MenuBack`](../reference.md#menuback), [`MenuChanged`](../reference.md#menuchanged),
  [`MenuChosen`](../reference.md#menuchosen), [`MenuItem`](../reference.md#menuitem),
  [`NineSlice`](../reference.md#nineslice), [`Parallax`](../reference.md#parallax),
  [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Recording`](../reference.md#recording),
  [`SafeArea`](../reference.md#safearea), [`SpriteSheet`](../reference.md#spritesheet),
  [`Text`](../reference.md#text), [`TextBox`](../reference.md#textbox),
  [`TextBoxFinished`](../reference.md#textboxfinished),
  [`TextStyle`](../reference.md#textstyle), [`UiPlugin`](../reference.md#uiplugin),
  [`VAlign`](../reference.md#valign). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/screens/src/lib.rs`.

## See also

- Guide: [Menus, HUDs and screens](../ui.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
