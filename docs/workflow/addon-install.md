# Installing the add-on

The add-on is a folder of plain Python, `tools/blender/bevy_ps2_props/`, MIT like the
rest. It needs Blender 4.2 or later (made and tested with 5.1).

## Make the zip and install it

```sh
tools/blender/build-addon.sh          # writes target/bevy_ps2_props.zip
```

In Blender: **Edit → Preferences → Add-ons → the arrow at the top right → Install
from Disk...**, choose `bevy_ps2_props.zip`, and tick "bevy-ps2 properties" if it is
not ticked already. This is how the add-on's test installs it. (The zip also has an
extension manifest, `blender_manifest.toml`; installing it as an extension has not
been tried.)

The zip holds the add-on and copies of three files it shares with the converter, so
that both go by the same rules: `props.py` (the checks), `lod.py` (the level-of-detail
arithmetic) and `engine-properties.json` (the engine's own properties). After pulling
a new version of the engine, build the zip and install it again.

## Where the panel is

- The 3D view's sidebar (press **N**), tab **bevy-ps2**: the panels "Object" and
  "Scene / Game".
- The Properties editor: the **Object** tab has a panel "bevy-ps2" (the same as
  "Object"), and the **Scene** tab has one (the same as "Scene / Game").
- **Add → bevy-ps2** in the 3D view: a new object of one of the game's kinds.

## How it finds the game

Save the .blend **inside the game's folder**, anywhere under it:

```
my-game/
    Cargo.toml
    assets/
        properties.json     ← the list the build writes
    art/
        yard.blend          ← found from here
```

The add-on walks up from the .blend's folder until it finds `assets/properties.json`
(or a `Cargo.toml` beside a folder `assets`). The first line of the panel says what it
found:

![The panel's first line: which game, how many kinds, when the list was read](../images/workflow/panel-search.png)

A .blend kept elsewhere: choose the list by hand in the **Scene / Game** tab
("List"). The path is stored **relative to the .blend**, so the pair can move
together and no folder of your computer ends up in the file.

Without any list the panel still works, with the engine's own properties only: no
kinds, nothing of the game's.

## It follows the code by itself

Every second and a half the add-on looks at the list file's date. When a build has
rewritten it, the add-on reads it again and redraws: a kind added in Rust is in the
`Kind` dropdown and under **Add → bevy-ps2** before you have switched windows. The
time on the panel's first line is when it last read.

The round arrow beside that line (**Reload**) reads it at once.

The watching stops while no list is set, and costs one look at a file's date
otherwise.

## What it does, and what it never does

| It does | It never does |
|---|---|
| Reads `assets/properties.json` | Changes the list, or any Rust file |
| Writes **ordinary custom properties** on objects, the same as typing them in Object → Custom Properties | Stores anything of its own in the object: no hidden data |
| Renames a collection, when you press a Role button | Renames anything by itself |
| Exports to the game's `assets/` folder, when you press Export | Runs the game's build |
| Writes `InstanceOf` and `PropSpawn` on collection instances, on Mark copies, on saving and on exporting | |

A file made with the add-on opens, exports and converts the same **without** it. A
file made without it shows up in the panel as it is.

## Testing it

```sh
tools/blender/test-addon.sh
```

Starts a Blender without a window and with settings of its own (yours are not
touched), installs the zip, and does what a person would through the same buttons:
sets kinds and fields, places copies, checks the scene, fixes it, exports, converts
the export and looks for every property in the `.scn`; then changes the list file and
sees the panel follow. About 90 checks; it ends with `addon-test: PASS`.

It is not part of CI: the CI machines have no Blender. Run it after changing the
add-on, `tools/props.py` or `tools/engine-properties.json`.

## Try changing

| Change | What happens |
|---|---|
| Add a kind `Barrel` to the list file while Blender is open (the test does this by writing the file) | Within two seconds `Barrel` is among the kinds and **Add → bevy-ps2 → Barrel** makes an empty in its shape |
| Change a default in the list (`Brightness` 1 → 1.5) | Every lamp that set nothing shows 1.5, greyed; `Lamp.B`, which set 3.5, keeps it |
| Remove a kind from the list | Its objects turn red: **Check scene** lists each with "the game has no kind called that" |
| Disable the add-on | The panels go; every custom property is still there |

Next: [The panel](addon-panel.md)
