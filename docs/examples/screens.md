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

- **Features:** [A scrolling 2D camera and parallax](../features/camera-2d.md), [Fades between screens](../features/fades.md), [Menus](../features/menus.md), [Panels, bars and icons](../features/panels-and-bars.md), [Pause](../features/pause.md), [Recorded input and games that play by themselves](../features/recorded-input.md), [Anchors and the TV's safe area](../features/safe-area.md), [A text box that types](../features/text-box.md)
- **Properties:** none: it reads no custom property from Blender.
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
