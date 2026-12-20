// One example's page in the gallery: the game running, what it shows, its code, and a
// browser for its files. The game is run by player.js, the same module the page of
// ./x web --run uses; what is here is the page around it.
//
// The address says which example and, if it likes, which file is open:
//   example.html?example=scene&file=src/lib.rs
//   example.html?example=scene&file=built:levels/LVL_Hamlet.scn    (a file the game loads)
import { play, webAudio, KEYS_HELP } from "./player.js";
import { highlight, colourSnippets } from "./highlight.js";

const address = new URLSearchParams(location.search);
const $ = (id) => document.getElementById(id);
const element = (kind, className, text) => { const e = document.createElement(kind); if (className) e.className = className; if (text !== undefined) e.textContent = text; return e; };
const bytes = (n) => (n >= 1048576 ? `${(n / 1048576).toFixed(1)} MB` : n >= 1024 ? `${Math.ceil(n / 1024)} KB` : `${n} bytes`);

const gallery = await (await fetch("gallery.json")).json();
const name = address.get("example") ?? gallery.examples[0].name;
const place = gallery.examples.findIndex((example) => example.name === name);
if (place < 0) {
    document.querySelector(".wrap").replaceChildren(element("p", "notice", `There is no example called ${name}.`));
    throw new Error(`no example called ${name}`);
}
const folder = `examples/${name}/`;
const info = await (await fetch(`${folder}info.json`)).json();

// --- The top of the page -------------------------------------------------------------
document.title = `${name} · bevy-ps2 examples`;
$("name").textContent = name;
$("description").textContent = info.description;
for (const tag of info.tags) $("tags").append(element("span", "tag", tag), " ");
for (const [id, other, label] of [["previous", gallery.examples[place - 1], (n) => `← ${n}`], ["next", gallery.examples[place + 1], (n) => `${n} →`]]) {
    if (other) { $(id).href = `example.html?example=${other.name}`; $(id).textContent = label(other.name); }
}
$("header").innerHTML = info.header;
colourSnippets($("header"));
if (!info.header) $("about").hidden = true;
if (info.guide) {
    $("guide").hidden = false;
    const link = element("a", "", info.guide.title);
    link.href = info.guide.url ?? `docs/${info.guide.page}.html`;
    $("guide").append("The guide to this: ", link);
}

// --- The game --------------------------------------------------------------------------
// One of the two programs on the page has the keyboard, or neither: the game, or the
// model viewer. A click on a picture gives it the keyboard; a click anywhere else takes
// it away, so that the arrow keys scroll the page again.
let keyboard = "game";
const stages = { game: $("stage") };
function giveKeyboard(to) {
    keyboard = to;
    for (const [who, stage] of Object.entries(stages)) stage?.classList.toggle("keyboard", who === to);
}
addEventListener("pointerdown", (e) => {
    const stage = Object.entries(stages).find(([, s]) => s?.contains(e.target));
    giveKeyboard(stage ? stage[0] : null);
});

const audio = webAudio();
const fetched = new Map();      // the game's files, kept for a restart and for the viewer
const run = `${folder}run/`;
let game = null, starts = 0;
// Whether the game may play by itself (bevy_ps2::self_play): not until the player asks,
// with F1 or the button, which start it again that way.
let selfPlay = false;
const log = $("log");
const print = (text) => { log.textContent += text + "\n"; log.scrollTop = log.scrollHeight; };

async function startGame(asked = false) {
    $("self-play").textContent = selfPlay ? "Play it yourself" : "Play by itself";
    $("self-play").classList.toggle("on", selfPlay);
    const mine = ++starts;
    game?.stop();
    game = null;
    log.textContent = "";
    $("state").textContent = ""; $("state").className = "state"; $("state").title = "";
    $("pause").textContent = "Pause";
    let started;
    try {
        started = await play({ name, base: run, canvas: $("screen"), state: $("state"), print, audio, fetched,
                               sizes: { ram: address.get("ram"), vram: address.get("vram") }, keys: () => keyboard === "game",
                               selfPlay, onSelfPlay: (on) => { selfPlay = on; startGame(true); } });
    } catch (error) {
        $("state").textContent = `The program could not be started: ${error}`; $("state").className = "state error";
        return;
    }
    // Restart pressed again while this one was loading: the later one stays.
    if (mine !== starts) return started.stop();
    game = started;
    // The page opened on a model (its address named one): the viewer keeps running, and
    // the game waits for its Resume. Otherwise the game runs and a viewer waits.
    if (stages.model && !asked) pauseGame(); else pauseModel();
}
function pauseGame() { if (game && !game.paused) { game.pause(); $("pause").textContent = "Resume"; } }

if (info.runs) {
    $("keys").textContent = `${KEYS_HELP} · click the picture to give it the keyboard and the mouse`;
    $("keys").append(element("br"), "The game waits for you: games that drive themselves for their checks do so only after Play by itself (or F1).");
    if (!info.picture) document.body.classList.add("text-only");
    if (info.ends !== null) $("keys").append(element("br"), info.ends === 0 ? "This program does all it does at once and then ends. Restart runs it again."
        : `This example stops by itself when its checks have run, ${info.ends} frames in; its last picture stays. Restart runs it again.`);
    $("restart").onclick = () => { giveKeyboard("game"); startGame(true); };
    $("self-play").onclick = () => { $("self-play").blur(); selfPlay = !selfPlay; giveKeyboard("game"); startGame(true); };
    $("pause").onclick = () => {
        if (!game) return;
        if (game.paused) { game.resume(); $("pause").textContent = "Pause"; pauseModel(); } else pauseGame();
    };
    $("full").onclick = () => $("stage").requestFullscreen?.();
    giveKeyboard("game");
    startGame();
} else {
    $("play").hidden = true; $("play").style.display = "none";
    $("why-not").hidden = false;
    $("why-not").textContent = info.why_not;
}

// --- The files ---------------------------------------------------------------------------
const files = info.files;
const key = (file) => (file.group === "built" ? "built:" : "") + file.path;
const KINDS = { code: "", image: "picture", sound: "sound", model: "3D", other: "" };
const buttons = new Map();      // a file's key → its buttons in the tree and the tabs

// The tree: the example's own folder, then what the build made of its assets.
function tree(root, list, label, note) {
    const top = root.appendChild(element("details"));
    top.open = true;
    const summary = top.appendChild(element("summary", "", label));
    if (note) summary.append(" ", element("span", "dim", note));
    const folders = new Map([["", top]]);
    const folderFor = (path) => {
        if (folders.has(path)) return folders.get(path);
        const cut = path.lastIndexOf("/");
        const inside = folderFor(cut < 0 ? "" : path.slice(0, cut)).appendChild(element("details"));
        inside.open = true;
        inside.appendChild(element("summary", "", `${path.slice(cut + 1)}/`));
        folders.set(path, inside);
        return inside;
    };
    // Folders first at each level, as a file manager shows them.
    const depthFirst = [...list].sort((a, b) => {
        const [x, y] = [a.path.split("/"), b.path.split("/")];
        for (let i = 0; ; i++) {
            const [lastX, lastY] = [i === x.length - 1, i === y.length - 1];
            if (lastX !== lastY) return lastX ? 1 : -1;
            if (x[i] !== y[i]) return x[i] < y[i] ? -1 : 1;
            if (lastX) return 0;
        }
    });
    for (const file of depthFirst) {
        const cut = file.path.lastIndexOf("/");
        const button = folderFor(cut < 0 ? "" : file.path.slice(0, cut)).appendChild(element("button", "file"));
        button.append(element("span", "name", file.path.slice(cut + 1)), element("span", "kind", KINDS[file.kind]), element("span", "kind", bytes(file.size)));
        button.title = file.path;
        button.onclick = () => open(file);
        buttons.set(key(file), [button]);
    }
}
// The example's own files, without Blender's: a page cannot show those.
tree($("tree"), files.filter((file) => file.group === "source" && !/\.blend1?$/.test(file.path)), `examples/${name}/`);
const built = files.filter((file) => file.group === "built");
if (built.length) tree($("tree"), built, "built/", "what the build made of assets/: the files the game loads");

// The tabs: the code, which is what most readers came for.
for (const file of files.filter((f) => f.group === "source" && f.kind === "code" && (f.path.startsWith("src/") || !f.path.includes("/")))) {
    const tab = $("tabs").appendChild(element("button", "", file.path.replace(/^src\//, "")));
    tab.title = file.path;
    tab.onclick = () => open(file);
    buttons.get(key(file)).push(tab);
}

function details(rows) {
    const table = element("table", "details");
    for (const [what, value] of rows) {
        const row = table.appendChild(element("tr"));
        row.append(element("td", "", what), element("td", "", value));
    }
    return table;
}

let opened = 0;
async function open(file, quietly = false) {
    const mine = ++opened;
    for (const [which, list] of buttons) for (const button of list) button.classList.toggle("open", which === key(file));
    stopModel();
    const about = $("about-file"), content = $("content");
    const where = file.group === "built" ? `built/${file.path}` : `examples/${name}/${file.path}`;
    about.replaceChildren(element("b", "", where), element("span", "dim", bytes(file.size)));
    if (file.url) {
        const raw = about.appendChild(element("a", "", "the file itself"));
        raw.href = folder + file.url;
        if (file.kind !== "code" && file.kind !== "image") raw.download = file.path.split("/").pop();
        else raw.target = "_blank";
    }
    if (!quietly) {
        address.set("file", key(file));
        history.replaceState(null, "", `?${address}`);
    }
    const pad = element("div", "pad");
    if (file.kind === "code") {
        about.append(element("span", "dim", `${file.lines} lines`));
        const text = await (await fetch(folder + file.url)).text();
        if (mine !== opened) return;
        const code = element("pre", "code");
        // Very long files (a scene exported as text) are shown without colours.
        code.innerHTML = highlight(text, text.length > 600000 ? "text" : file.language);
        content.replaceChildren(code);
        return;
    }
    if (file.kind === "image") {
        const box = pad.appendChild(element("div", "picture"));
        const picture = box.appendChild(element("div", "frame")).appendChild(element("img"));
        picture.src = folder + file.picture; picture.alt = file.path;
        const side = box.appendChild(element("div"));
        side.append(details(file.details));
        // Enlarged by whole numbers, so that every pixel of the picture is a square.
        const zoom = side.appendChild(element("div", "controls"));
        const fit = Math.max(1, Math.min(8, Math.floor(512 / Math.max(file.width ?? 512, file.height ?? 512))));
        const set = (times) => {
            if (file.width) picture.style.width = `${file.width * times}px`;
            for (const button of zoom.children) button.classList.toggle("on", button.textContent === `${times}×`);
        };
        for (const times of [1, 2, 4, 8]) zoom.appendChild(element("button", "", `${times}×`)).onclick = () => set(times);
        set([1, 2, 4, 8].filter((times) => times <= fit).pop());
    } else if (file.kind === "sound") {
        const sound = pad.appendChild(element("audio"));
        sound.controls = true; sound.src = folder + file.url; sound.preload = "metadata";
        pad.append(details(file.details));
    } else if (file.kind === "model") {
        showModel(file, pad);
    } else {
        pad.append(element("p", "", file.note ?? ""));
        if (file.hex) {
            pad.append(element("p", "dim", `Its first ${file.hex.length / 2} bytes:`));
            const pairs = file.hex.match(/../g);
            const rows = [];
            for (let at = 0; at < pairs.length; at += 16) {
                const row = pairs.slice(at, at + 16);
                const text = row.map((pair) => { const c = parseInt(pair, 16); return c >= 32 && c < 127 ? String.fromCharCode(c) : "."; }).join("");
                rows.push(`${at.toString(16).padStart(4, "0")}  ${row.join(" ").padEnd(47)}  ${text}`);
            }
            pad.append(element("pre", "hex", rows.join("\n")));
        }
    }
    content.replaceChildren(pad);
}

// --- A model, in the viewer --------------------------------------------------------------
// The viewer is a program built with the engine (tools/viewer). It is started like a
// game, with the example's own files and one more that says which scene to show; the
// mouse reaches it as the controller's sticks.
let model = null, modelStarts = 0;
function stopModel() { modelStarts++; model?.stop(); model = null; delete stages.model; }
function pauseModel() { if (model && !model.paused) { model.pause(); model.button.textContent = "Resume"; } }

function showModel(file, pad) {
    const figures = file.figures;
    const box = pad.appendChild(element("div", "model"));
    const stage = box.appendChild(element("div", "model-stage"));
    const canvas = stage.appendChild(element("canvas", "screen"));
    canvas.tabIndex = 0;
    const controls = stage.appendChild(element("div", "controls"));
    const button = (label, title) => { const b = controls.appendChild(element("button", "", label)); b.title = title; return b; };
    const pause = button("Pause", "Stop the frames, and go on");
    const turn = button("Turn", "The slow turn, on and off (X)");
    const animation = button("Next animation", "The next animation, and after the last one none (Z)");
    const reset = button("First view", "Back to where the camera started (Enter)");
    const full = button("Full size", "As large as the screen; Esc comes back");
    const state = controls.appendChild(element("span", "state"));
    animation.disabled = figures.animations.length === 0;
    stage.appendChild(element("p", "hint", "Drag: turn it round · wheel: nearer and farther · with the keyboard (click the picture first): arrows turn, Q and E move in and out."));

    const side = box.appendChild(element("div"));
    if (file.source) side.append(element("p", "dim", `What Blender exported. The build turns it into built/${file.scene}, which is what the game loads and what is shown here.`));
    const count = (n, one, many = `${one}s`) => `${n.toLocaleString()} ${n === 1 ? one : many}`;
    const rows = [
        ["triangles", `${figures.triangles.toLocaleString()} in ${count(figures.meshes, "mesh", "meshes")}, ${figures.corners.toLocaleString()} corners`],
        ["objects", `${figures.objects}: ${[[figures.with_mesh, "with a mesh"], [figures.empties, "empty"], [figures.cameras, "camera"], [figures.suns, "sun"], [figures.point_lights, "point light"]]
            .filter(([n]) => n).map(([n, what]) => `${n} ${what}`).join(", ")}`],
        ["materials", `${figures.materials}${figures.baked ? ", some with baked light (shown as painted)" : ""}${figures.see_through.length ? `, some ${figures.see_through.join(" and ")}` : ""}`],
        ["size", `${figures.size_m.join(" × ")} m`],
        ["textures", figures.textures.length ? `${figures.textures.length}, ${figures.texture_vram_kb} KB of video memory` : "none"],
        ...figures.textures.map((texture) => ["", `${texture.path.split("/").pop()}: ${texture.size}, ${texture.stored}, ${texture.vram_kb} KB`]),
        ["animations", figures.animations.length ? figures.animations.map((a) => `${a.name} (${a.seconds} s)`).join(", ") : "none"],
    ];
    if (figures.vertex_colours) rows.splice(3, 0, ["vertex colours", "yes"]);
    if (figures.armatures) rows.push(["bones", `${figures.bones} in ${count(figures.armatures, "armature")}`]);
    if (figures.properties.length) rows.push(["custom properties", figures.properties.join(", ")]);
    side.append(details(rows));
    const modelLog = side.appendChild(element("pre", "log"));

    if (!gallery.viewer) { state.textContent = "The viewer was not built: see the output of ./x gallery."; state.className = "state error"; return; }

    // The mouse: how far it was dragged and the wheel turned since the last frame, sent as
    // the left stick and the right stick (a stick holds at most 127: the rest waits).
    const drag = { x: 0, y: 0, wheel: 0 }, taps = [];
    let held = false;
    canvas.addEventListener("pointerdown", (e) => { held = true; canvas.setPointerCapture(e.pointerId); });
    canvas.addEventListener("pointerup", () => { held = false; });
    canvas.addEventListener("pointercancel", () => { held = false; });
    canvas.addEventListener("pointermove", (e) => { if (held) { drag.x += e.movementX; drag.y += e.movementY; } });
    canvas.addEventListener("wheel", (e) => { drag.wheel += e.deltaY * (e.deltaMode === 1 ? 4 : 0.15); e.preventDefault(); }, { passive: false });
    const some = (of) => { const part = Math.max(-127, Math.min(127, Math.round(drag[of]))); drag[of] -= part; return part; };
    const input = (ports) => {
        const sticks = ports[0].sticks;
        sticks[0] += some("x"); sticks[1] += some("y"); sticks[3] += some("wheel");
        // A button on the page is the controller's button held for two frames.
        for (const tap of taps) { ports[0].buttons |= tap.bit; tap.frames--; }
        while (taps.length && taps[0].frames <= 0) taps.shift();
    };
    const tap = (bit) => { if (model?.paused) resume(); taps.push({ bit, frames: 2 }); };
    turn.onclick = () => tap(0x2000);
    animation.onclick = () => tap(0x4000);
    reset.onclick = () => tap(0x8);
    full.onclick = () => stage.requestFullscreen?.();
    const resume = () => { model.resume(); pause.textContent = "Pause"; pauseGame(); };
    pause.onclick = () => { if (!model) return; if (model.paused) resume(); else pauseModel(); };

    stages.model = stage;
    const mine = ++modelStarts;
    // The game waits while a model is looked at: two programs drawing at once is a lot.
    pauseGame();
    const lines = [];
    play({ name, base: run, wasm: "viewer/viewer.wasm", extra: { "viewer.txt": new TextEncoder().encode(`${file.scene}\n${figures.view}\n`) },
           canvas, state, print: (text) => { lines.push(text); modelLog.textContent = lines.slice(-40).join("\n"); modelLog.scrollTop = modelLog.scrollHeight; },
           fetched, keys: () => keyboard === "model", input })
        .then((started) => {
            if (mine !== modelStarts) return started.stop();
            model = started;
            model.button = pause;
        }, (error) => { state.textContent = `The viewer could not be started: ${error}`; state.className = "state error"; });
}

// The file the address names, or the example's main file.
const wanted = address.get("file");
const first = files.find((file) => key(file) === wanted) ?? files.find((file) => file.path === "src/lib.rs") ?? files.find((file) => file.kind === "code") ?? files[0];
if (first) {
    await open(first, true);
    // A file named in the address is what the visitor came for.
    if (wanted && key(first) === wanted) $("viewer").scrollIntoView();
}
