# The examples' gallery

One web site with every example in it: a page of cards with a picture each, and a page
per example where the game runs, with its code, its files and its 3D models beside it.
It is for looking round the engine without building each example by hand, and for
reading how an example works while it is running in front of you. This book is part of
the same site, as pages with a sidebar, a search box and links into the examples (see
[The book on the site](#the-book-on-the-site)).

```sh
./x gallery --run          # build everything, then serve it on http://localhost:8000/
```

The site is made on your machine and written to `target/gallery/`. Nothing is published
anywhere, and its pages ask no other site for anything: no fonts, no libraries, no
network once the folder is served.

## Building and serving it

| Command | What it does |
|---|---|
| `./x gallery` | Builds every example for the web (release) and writes the site |
| `./x gallery --run` | ... and serves it on `http://localhost:8000/` until Ctrl-C (`--port=8080` for another port) |
| `./x gallery quads scene` | Only these examples again; the other pages stay as they were |
| `./x gallery --no-build` | Writes the pages again from what the last build left in `target/`, without cargo: for work on the pages themselves |
| `./x gallery --docs` | Only the book: writes `target/gallery/docs/` from `docs/` in about a second, builds nothing, leaves the examples' pages as they are |
| `./x gallery --docs --run` | ... and serves it; open `http://localhost:8000/docs/` |
| `python3 tools/gallery.py --self-test` | Builds the site for two examples into `target/gallery-test/` and checks it (see [Checks](#checks)) |
| `python3 tools/gallery.py --docs --self-test` | Only the book's checks, on the book alone, in a second |

It needs what `./x web` needs (see [Getting started](getting-started.md)), and Node
for the thumbnails.

The first run compiles every example, one after another: 8 minutes on the machine it
was measured on (an Apple M-series laptop, five build jobs, with Bevy itself already
compiled; from nothing it is longer by that). A second run with nothing changed takes
about 20 seconds, because cargo has nothing to do and a thumbnail is only taken again
when its program or its files changed. The folder is about 150 MB, nearly all of it the
programs themselves (about 3 MB each).

The site is a folder of files, but a browser will not load a program from a `file:`
address: serve it, with `--run` or any static web server
(`python3 -m http.server --directory target/gallery`).

An example that fails to build does not stop the others. It still gets its page, with
its code and a line saying it did not build; the failures are listed at the end with
the log to read (`target/gallery-logs/<example>.log`), and the command's exit status
is 1.

## What is on a page

**The gallery** (`index.html`): a card for each example with its name, its one-line
description, a few tags and a picture. The box at the top filters by any word of the
name, the description or a tag; the tags beside it filter by one tag.

- The description is the `description` in the example's `Cargo.toml`.
- The tags are worked out from what the code uses: `3D` (a `Mesh3d`, a `Camera3d` or
  `Scenes`), else `2D`, else `no picture`; `sound`, `input`, `saves`; `Blender` if it
  has a `.glb`; `measuring program`. They are a help for finding things, not a
  statement about the example.
- The picture is the example's own, taken while the site is built: the program is run
  under Node for 150 frames and its frame buffer written as a PNG. If the picture is
  one colour then, it is taken later (every 30 frames, up to 900). The run then goes on
  to the example's `PS2TEST` line, which is how the site knows that an example stops by
  itself.

**An example's page** (`example.html?example=<name>`):

- The game, running, with the same keys, mouse, gamepads, sound, picture shape and
  output panel as the page of `./x web <game> --run`: both pages run the game with the
  same module, `web/player.js`. Under the picture: **Restart**, **Pause**, **Play by
  itself** and **Full size**. The game waits for you; **Play by itself** (or F1) starts
  it again playing by itself, as its test does (see
  [Input](input/more.md#games-that-play-by-themselves)). The game has the keyboard while its
  picture has the orange frame; click anywhere else and the arrow keys scroll the page
  again. Clicking the picture also takes the mouse, for the right stick; Escape gives it
  back.
- **What this example shows**: the `//!` header of the example's `src/lib.rs`, as
  readable text, and a link to the guide in this book that covers it. The guide is the
  one the header names, or the one README's feature table names in the example's row,
  or else the guide that mentions the example most.
- **Code and files**: a tree of the example's folder on the left and the open file on
  the right. The code files are also tabs across the top. Under the example's own
  folder the tree has `built/`: what the build made of `assets/`, which are the files
  the game loads (see [Assets and file names](assets.md)).

What opens a file depends on what it is:

| File | Shown as |
|---|---|
| Rust, TOML, Python and other text | Code with line numbers and colours |
| `.qoi` (the engine's picture format), `.png` | The picture, enlarged without smoothing, on squares that show where it is see-through; its size, its colours, how the console stores it and the video memory it takes |
| `.wav` | A player, with its length and format |
| `.scn` (a scene the game loads) and the `.glb` it was made from | The model in 3D, with its figures beside it |
| `.blend` | Not listed and not copied into the site: a page cannot show it |
| anything else | Its size and its first 256 bytes |

The address keeps the open file (`&file=src/car.rs`, `&file=built:levels/LVL_Circuit.scn`),
so a page with a file open can be linked to.

**The book** (`docs/index.html` and a page for each guide, `docs/<name>.html`): see the
next section. "Guides" at the top of the gallery leads there, and an example's page
links to the guide that covers it.

## The book on the site

Every page of `docs/` becomes a page of the site, written while the site is built with
everything it needs already in it, so it reads even with scripts turned off:

- **A sidebar** on the left with every page, in categories, in reading order; the page
  you are on is marked. On a phone it is behind the ☰ button.
- **The page**, with the category it is in above its title, and at the bottom the
  previous and the next page in reading order.
- **"On this page"**: the page's own headings, on the right in a wide window (the one
  you are reading is marked as you scroll), and in a box under the title in a narrower
  one.
- **A search box** at the top (press `/` to get there): it finds pages and sections by
  their titles, their headings and their first words, and shows where each word was
  found. Arrows choose, Enter opens. The index is a file the site build writes
  (`docs/search.js`, about 1.2 MB, loaded the first time the box is used): no server
  and no other site is asked.
- **Light or dark** as your system is set; code coloured as in the examples' pages, with
  a **Copy** button on each sample; tables that scroll sideways on a phone; a `#` beside
  each heading that links to it.

The **home page** (`docs/index.html`) is `docs/README.md`: its opening, its pictures, the
list under "Where to start" as cards, and each category's pages as cards.

**One file decides the order: `docs/README.md`.** Each `##` heading with a table of
pages under it is a category of the sidebar, and each row of the table, in order, is a
page; the row's description is the page's card on the home page and its description for
search engines. The text in the first column is the page's name in the sidebar. So
adding a page is two steps:

1. Write `docs/my-page.md` (a page in a folder, `docs/inside/my-page.md`, works the
   same way and is `docs/inside/my-page.html` on the site).
2. Add a row to the right table in `docs/README.md`:
   `| [My page](my-page.md) | What a beginner finds in it |`.

A row for a page in a folder that comes right after another page's row (the rows of
`inside/drawing.md` and its sister pages after `bevy-on-ps2.md`) is a chapter of that
page: the sidebar shows it indented under it. A diagram in `docs/images/` may be an SVG
file; it keeps its white background in the dark theme.

**Chapters, and the small games' pages.** The book is chapters by topic: an example, a
Blender property or a feature is a section of its topic's chapter, not a page
([Contributing](../CONTRIBUTING.md#chapters-where-examples-features-and-properties-are-explained)).
The one folder with an index of its own is `docs/examples/`: `docs/README.md` lists its
index (`examples/README.md`), a table of every example, and the pages in the folder are
the small complete games. The index says which pages are in the folder the same way
`docs/README.md` does for the book: each `##` heading with a table is a sub-category,
each row that links to a page of the folder is that page. On the site the folder is a
group at the end of the sidebar; its sub-categories fold away, and the one the page is
in is open. Such a page has a trail above its title (folder › sub-category, both links),
and its previous and next pages stay inside the folder. A picture in a page of a folder
is written `../images/<file>`, and a small one in a table as
`<img src="../images/examples/<name>.png" width="128" alt="<name>">`.

**Old addresses.** A page that was folded into a chapter keeps its address on the site:
`tools/doc-moves.tsv` lists each old page with where its text went, and the builder
writes a page at the old address that leads there.

A page that the contents do not list still gets its page, under "More pages" at the
end of the sidebar; the self-test counts that as a mistake. A row may also name a file
outside `docs/` (the changelog, the licences, the contributing rules); that file then
becomes a page of the book too.

Links keep working as they do on GitHub: a link to another `.md` page leads to its
page, a heading's anchor is GitHub's (a second heading of the same name gets `-1`), a
picture in `docs/images/` is shown, and a link to an example, or a path such as
`examples/dusk` written as code, leads to the example's page in the gallery. The
repository's front page (`README.md`) is the gallery's front page. A link to anything
else in the repository (a source file of a crate, the licence) is shown as plain text.
The old addresses of the guides (`doc.html?page=<name>`) lead to the new pages.

## The model viewer

A model is shown by a small program made with the engine itself, `tools/viewer`,
compiled for the web like any game. It loads the scene file with `Scenes::load`,
spawns it, and moves a camera round it. So the model is drawn by the same code and the
same model of the graphics chip as in a game: its textures as the console stores them
(256 colours), its vertex colours, its baked light, see-through and cut-out materials,
objects with a `Rotate` property turning, and its animations playing.

- Drag: turn it round. Wheel: nearer and farther.
- **Next animation** goes through the scene's animations, and after the last one to
  none. **Turn** switches the slow turn on and off. **First view** puts the camera
  back.
- With the keyboard (click the picture first): arrows turn, Q and E move in and out,
  Z is the next animation, X the slow turn, Enter the first view.

Beside it are the scene's figures, read from the scene file while the site is built:
triangles, meshes, objects by kind, materials, textures with the video memory each
takes, animations with their lengths, bones, and the custom properties its objects
carry.

A `.glb` in `assets/` is shown as the `.scn` the build made of it, since that is what
a game loads. A collision scene (`COL_...`) is shown too, in plain grey: a game never
draws it, but here its surfaces can be looked at.

The page hands the viewer the example's files, as it does for the game, and one more,
`viewer.txt`, which names the scene and says where its middle is and how large it is
(`tools/gallery.py` works that out). The mouse reaches the program as the controller's
sticks: how far it was dragged since the last frame is the left stick, the wheel is
the right one. While a model is open the game is paused, and the other way round.

## How it is put together

| Part | What it is |
|---|---|
| `tools/gallery.py` | The generator: Python's standard library only. Builds each example with `./x web <name> --release`, copies what a page needs, writes the lists the pages read |
| `tools/gallery-shot.mjs` | Runs a program under Node with `web/ps2.js` and writes its picture as a PNG: the thumbnails |
| `tools/viewer/` | The model viewer, a workspace member of its own |
| `web/gallery/` | The pages: `index.html`, `example.html` with `example.js`, `gallery.css`, and `highlight.js`, the code colouring, written for this site; `docs.css` and `docs.js` for the book's pages; `doc.html`, which sends an old address of a guide to its page |
| `web/player.js` | Runs a game on a page. Shared with `web/index.html`, the page of `./x web --run` |

What `target/gallery/` holds:

```text
index.html  example.html  doc.html  gallery.css  example.js  highlight.js  ps2.js  player.js
docs.css  docs.js            the book's look, and its search, copy buttons and code colours
gallery.json                 a line for each example: name, description, tags, picture
viewer/viewer.wasm           the model viewer
docs/index.html              the book's home page (docs/README.md)
docs/<page>.html             a page of the book, whole: sidebar, headings, previous and next
docs/search.js               the search index: a line for each heading of each page
docs/images/                 the pictures the pages show
examples/<name>/
    info.json                the header, the guide, and every file with what is known of it
    thumb.png                the card's picture
    run/                     what a page needs to run it, laid out as ./x web lays it out:
                             <name>.wasm, <name>.files.json, the converted assets
    files/                   a copy of the example's folder (without .blend files)
    preview/                 each .qoi picture as a PNG, for the browser
```

Everything is copied or made when the site is built. Nothing of it is kept in git.

### A new example gets in by itself

The generator takes every folder in `examples/` that has a `Cargo.toml`. A new example
needs nothing more to appear; what makes its page good is what makes the example good:

- a `description` in its `Cargo.toml` (the card's line);
- a `//!` header in `src/lib.rs` that says what it shows and which keys do what;
- a picture on screen within its first few seconds.

An example that a web page cannot run is listed in `tools/matrix` (`SKIP_WEB`) with the
reason. The gallery reads that list: such an example is not built, and its page shows
its code and files and the reason in place of the game. (`oops` is in that list
because it fails, which is the thing it shows; the gallery runs it.)

## Checks

`python3 tools/gallery.py --self-test` builds the site for `quads` and `scene` into
`target/gallery-test/` and checks, among other things, that

- the pages, the viewer and the guides are there, and no page asks another site for
  anything;
- each example's sources, its Blender exports and the files the game loads are in its
  list, and every file a page is given an address for exists;
- a level's figures are right, and a `.glb` is shown as the scene made of it;
- a texture's preview is the picture in the `.qoi` file, pixel for pixel;
- each thumbnail is a picture and not one colour;
- each game, loaded from the site's files with the module the page uses, reaches
  `PS2TEST status=0`;
- the viewer shows a level, the picture changes when the stick turns the camera, a
  character's first animation plays, and a scene that is not there is an error with a
  message;
- the code colouring gives back every character of every source file
  (`tools/gallery-check.mjs`), and handles Rust's awkward corners: lifetimes against
  characters, raw strings, nested comments;
- the Markdown renderer makes the pieces the guides use;
- the book: every page of `docs/` has its page, every page is in a category of
  `docs/README.md`, the home page has its cards, each page marks itself in the sidebar,
  every link and picture on the book's pages leads to a file and a heading that are
  there, no page asks another site for anything, and the search index has every page.
  `--docs --self-test` runs only these, without building anything.

CI runs it in the web job, after the examples' own checks, where both examples are
already built.

## What it does not do

- **It is not published.** No workflow deploys it. The site is static and has no
  links out, so a next step could be to publish it beside the API documentation with
  the existing docs workflow (`.github/workflows/docs.yml`); that has not been done,
  and at about 150 MB it wants a thought about size first.
- **Some examples stop by themselves.** An example is its own test. Most report their
  checks and go on running, but eleven end the program when their checks have run, or
  have no frame loop at all (`scene`, `music`, `saves`, `triangle`, `vu1test`, `oops`
  and the ones that only print). On their pages the last picture stays and a line
  says so; Restart runs them again.
- **A thumbnail is the picture 150 frames in**, whatever the example was doing then:
  often its scripted checks, not its best moment.
- **No sound in a thumbnail, and none checked.** Sound on a page is what
  `./x web --run` gives; it has been listened to by nobody in CI.
- **The viewer shows a scene, not a material editor.** No wireframe, no list of
  objects to switch on and off, no light to move. An `.obj` file is shown as text.
- **Blender files are left out.** A `.blend` cannot be shown on a page, so the tree does
  not list it (and with it the `art/` folder, where an example keeps nothing else).
- **The search is by words, not by meaning.** It finds the words as they are typed
  (`light` finds "lights" and "lighting", `lit` does not find "light"), and it reads
  only the first words of each section, not the code samples.
- **The book's pages are for a served site.** They read from a `file:` address, but
  the code colours and the search need it served, as the rest of the site does.
- **Code is coloured, not understood.** The colouring knows what a token is; there
  are no links from a name to where it is defined.
- **Not run on a console**, and nothing to run there: the gallery is for the browser.
  It changes nothing in what a console build compiles.
