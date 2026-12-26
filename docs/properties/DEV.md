# `DEV_<Name>` collections

Category: [Properties](README.md) › Naming conventions

## What it does

A collection whose name starts with `DEV_`, or has none of the four prefixes, stays in
the `.blend` file. It is the place for notes, reference pictures, size guides and
things not finished yet.

## Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Do not give
it an exporter: **File → Export → Export All Collections** writes only the collections
that have one.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](../images/blender/collections.png)

## Value and default

| | |
|---|---|
| Value | Any name: `DEV_Notes`, `DEV_Reference` |
| Default | A collection without `LVL_`, `COL_`, `PROP_` or `CH_` is treated the same way |

## What it becomes in the game

Nothing. No file is written for it, so the build and the game never see it. The other
four prefixes are [`LVL_`](LVL.md), [`COL_`](COL.md), [`PROP_`](PROP.md) and
[`CH_`](CH.md); see [Scenes from Blender](../features/scenes-from-blender.md).

## Example

In Blender, a collection named:

```text
DEV_Notes         no exporter, no file
```

In Rust there is nothing to write: the game cannot ask for it.

## Shown by

No example shows this yet. The small scene of the Blender screenshots
(`tools/doc-shots/blender_shots.py`) has a `DEV_Notes` collection with one object,
`Reference`, which is what the picture above shows.

## Used in

Every example in which `"DEV_` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

**None.** No example's code or assets have it.

## Limits and messages

- The prefix itself is a habit, not a rule the tools check: what keeps a collection out
  of the game is that it has no exporter. A `DEV_` collection that is given an exporter
  into `assets/` is converted like any other file.
- The build prints nothing about it.
- The guide: [From Blender to the PS2: the layout](../BLENDER.md#the-layout).
