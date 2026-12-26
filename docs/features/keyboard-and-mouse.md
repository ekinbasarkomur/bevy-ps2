# Keyboard and mouse as the controller

Category: [Features](README.md) › Input

## What it is

Games read only the controller. In a browser and in the window of the PC build, the
keyboard and the mouse imitate the controller in port 1: pressing Space is exactly
pressing ✕. The layout is fixed and the same for every game.

## Turn it on

Nothing in the game. Run it in the PC's window or on the web page, and click the
picture to hand it the mouse.

## Smallest example

```sh
./x pc <game> --run       # a window: keyboard, mouse and sound
./x web <game> --run      # a page in the browser
```

## Settings and defaults

The layout cannot be changed. Keys are named by where they are on the keyboard, not by
what is printed on them.

| Controller | Keyboard and mouse |
|---|---|
| Left stick | W A S D, at full tilt |
| Right stick | Mouse movement; it springs back to the centre when the mouse stops |
| D-pad | Arrow keys |
| △, □, ○, ✕ | F, C, V, Space: laid out like the controller's diamond |
| L1, R1 | Q, E |
| L2, R2 | Right mouse button, left mouse button |
| L3, R3 | Left Shift, middle mouse button |
| SELECT, START | Tab, Enter |
| (not a button) | Escape gives the mouse back; F1 starts the game again playing by itself |

## Blender properties

None: this is set in code.

## Example program

None yet. Every example that reads the controller can be played this way in the window
and on the page; none is about the keyboard itself.

## Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

## Cost and limits

- Console status: not for the console. This is the PC build's window and the web page.
- A steady 16 pixels of mouse movement a frame is full tilt of the right stick. No dead
  zone is added: the game's own applies as for a pad.
- The keyboard and mouse are always port 1 and count as a controller that is plugged in.
- The PC's window cannot hold the pointer inside it: at the edge of the screen the
  mouse stops turning the stick. A gamepad is not read in the window yet.
- In a browser a real gamepad is port 1 too, together with the keyboard and mouse.
- In a test or a plain PC build there is no controller at all.
- A game cannot read a key as a key: only the controller it imitates.

## Guide and reference

- Guide: [Input: Keyboard and mouse](../input.md#keyboard-and-mouse),
  [The three platforms](../input.md#the-three-platforms)
- Reference: [`Port`](../reference.md#port), [`self_play`](../reference.md#self_play)
- Related features: [The controller](gamepad.md),
  [A window on the PC build](pc-window.md),
  [Recorded input and games that play by themselves](recorded-input.md)
