// Runs a game on a page: fetches it and its files, starts it with ps2.js, and from then on
// feeds it the keyboard and gamepads, shows its picture on a canvas, plays its sound and
// says how it ended. Used by the page ./x web --run serves (index.html) and by the
// gallery's pages (tools/gallery/, docs/gallery.md), so both behave the same.
import { load, webAudio } from "./ps2.js";
export { webAudio };

// Keyboard, mouse and gamepad → the PS2 controller's button bits and sticks (see ps2-pad).
// One layout for every game, the same as the PC's window (crates/bevy_ps2/src/desktop/keys.rs;
// a test there keeps the tables equal). Keys by KeyboardEvent.code; the mouse's buttons as
// MouseLeft, MouseMiddle, MouseRight.
export const BIT = { select: 0x1, l3: 0x2, r3: 0x4, start: 0x8, up: 0x10, right: 0x20, down: 0x40, left: 0x80,
                     l2: 0x100, r2: 0x200, l1: 0x400, r1: 0x800, triangle: 0x1000, circle: 0x2000, cross: 0x4000, square: 0x8000 };
export const KEYS = { ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right", Space: "cross", KeyC: "square", KeyV: "circle", KeyF: "triangle",
                      MouseLeft: "r2", MouseRight: "l2", KeyQ: "l1", KeyE: "r1", ShiftLeft: "l3", MouseMiddle: "r3", Enter: "start", Tab: "select" };
// W A S D: the left stick, all the way (two keys together: its corner).
export const STICK = { KeyW: "up", KeyA: "left", KeyS: "down", KeyD: "right" };
// The mouse is the right stick: each frame, per axis, stick × spring + pixels moved × sensitivity,
// kept within −1 to 1. It springs back to the centre when the mouse stops; 16 pixels a frame is
// all the way.
export const MOUSE = { spring: 0.5, sensitivity: 1 / 32 };
// F1: start the game again playing by itself (or, when it does, again for the player).
export const OTHER = { selfPlay: "F1" };
const MOUSE_BUTTONS = ["MouseLeft", "MouseMiddle", "MouseRight"];       // by MouseEvent.button
// Standard gamepad layout, by button index.
const PAD = ["cross", "circle", "square", "triangle", "l1", "r1", "l2", "r2", "select", "start", "l3", "r3", "up", "down", "left", "right"];
// What a page can tell its reader about the keys.
export const KEYS_HELP = "W A S D: left stick · mouse: right stick (click the picture; Esc lets go) · Space C V F: ✕ □ ○ △ · " +
    "mouse buttons: R2 (left) L2 (right) R3 (middle) · Q E: L1 R1 · left Shift: L3 · arrows: d-pad · Enter: START · Tab: SELECT · " +
    "F1: play by itself · or plug in a gamepad · sound starts after the first key press";
// A stick's axis, −1 to 1, as the controller counts it: −127 to 127.
const raw = (v) => Math.sign(v) * Math.round(Math.min(1, Math.abs(v)) * 127);

// Starts the game `name` and returns its player.
//
//   base      where the game's files are, as ./x web lays them out: <name>.wasm,
//             <name>.files.json (the names of its asset files), <name>.memory.json, and
//             the asset files themselves. "" is the page's own folder.
//   wasm      the program's address, if it is not <base><name>.wasm
//   extra     more files to hand the program, name → bytes, beside those listed
//   canvas    where the picture goes; `state` an element for the line on how it ended
//   print     receives each line the program prints
//   audio     what webAudio() returned, or null for silence. A page that starts games
//             more than once makes one and passes it each time.
//   sizes     { ram, vram } in megabytes, from the page's address (?ram=64): they go
//             before the sizes the game names in its Cargo.toml
//   keys      called for each key press: false leaves the key to the page (a page with
//             more on it than the game takes keys only while the game has the focus).
//             Keys held with Ctrl, Cmd or Alt are always the browser's.
//   selfPlay  true: the game may play by itself (bevy_ps2::self_play): what F1 or a page's
//             "Play by itself" asks for. False (the default): a person plays, and games
//             that would drive themselves wait for the player.
//   onSelfPlay  called with the opposite of selfPlay when the player presses F1: the page
//             starts the game again that way. Without it F1 does nothing.
//   input     called each frame with the two controllers' { buttons, sticks } before they
//             are sent, to add to them (the gallery's model viewer adds the mouse)
//   fetched   a Map to keep fetched files in, for a page that starts games again
//
// The player: `game` (what ps2.js's load() returned), `selfPlay`, `paused`, pause(), resume(), and
// stop(), which ends the frame loop and lets go of the keyboard for good.
export async function play({ name, base = "", wasm = null, extra = {}, canvas, state = null, print = console.log, audio = null,
                             sizes = {}, keys = () => true, input = null, fetched = null,
                             selfPlay = false, onSelfPlay = null }) {
    const bytes = async (url) => {
        if (fetched?.has(url)) return fetched.get(url);
        const data = new Uint8Array(await (await fetch(url)).arrayBuffer());
        fetched?.set(url, data);
        return data;
    };
    // Asset files: ./x writes their names to <game>.files.json next to the game.
    const files = {};
    const list = await fetch(`${base}${name}.files.json`).then((r) => (r.ok ? r.json() : []), () => []);
    for (const file of list) files[file] = await bytes(`${base}${file}`);
    Object.assign(files, extra);

    // Saves go to this site's storage in the browser, under the game's name.
    const storage = {
        getItem: (key) => localStorage.getItem(`${name}:${key}`),
        setItem: (key, value) => localStorage.setItem(`${name}:${key}`, value),
        removeItem: (key) => localStorage.removeItem(`${name}:${key}`),
        keys: () => Object.keys(localStorage).filter((key) => key.startsWith(`${name}:`)).map((key) => key.slice(name.length + 1)),
    };
    // ?ram=64 pretends the machine has 64 MB instead of a PS2's 32, and ?vram=8 that it has 8 MB
    // of video memory instead of 4, for trying larger things. Without them, the sizes the game
    // names in its Cargo.toml (./x writes them to <game>.memory.json), or else a PS2's.
    const memory = await fetch(`${base}${name}.memory.json`).then((r) => (r.ok ? r.json() : {}), () => ({}));
    for (const [key, asked] of [["ram_mb", "ram"], ["vram_mb", "vram"]]) {
        if (sizes[asked] !== null && sizes[asked] !== undefined) memory[key] = Number(sizes[asked]);
    }
    const game = await load(await bytes(wasm ?? `${base}${name}.wasm`), { print, files, audio, storage, memory });
    const player = { game, selfPlay, paused: false };
    let stopped = false;

    // Keys and mouse buttons held, by name; the mouse's movement since the last frame, and
    // the right stick it makes.
    const held = new Set();
    let moved = [0, 0], aim = [0, 0];
    const free = (e) => !e.ctrlKey && !e.metaKey && !e.altKey;
    const down = (e) => {
        if (!free(e)) return;
        if (e.code === OTHER.selfPlay && onSelfPlay && keys(e)) { e.preventDefault(); if (!e.repeat) onSelfPlay(!selfPlay); return; }
        // preventDefault: Space and the arrows scroll nothing, Tab moves no focus, F starts
        // no find-as-you-type.
        if ((KEYS[e.code] || STICK[e.code]) && keys(e)) { held.add(e.code); e.preventDefault(); }
    };
    const up = (e) => held.delete(e.code);
    // The mouse: a click on the picture takes the pointer (Pointer Lock: the cursor hides
    // and the mouse moves without limit); Esc gives it back. Its buttons count only while
    // the pointer is the game's, so the click that takes it presses nothing.
    const locked = () => document.pointerLockElement === canvas;
    const lockable = typeof canvas.requestPointerLock === "function";
    const click = () => { if (lockable && !locked()) canvas.requestPointerLock()?.catch?.(() => {}); };
    const mouseDown = (e) => {
        if ((locked() || (!lockable && e.target === canvas)) && MOUSE_BUTTONS[e.button]) { held.add(MOUSE_BUTTONS[e.button]); e.preventDefault(); }
    };
    const mouseUp = (e) => { if (MOUSE_BUTTONS[e.button]) held.delete(MOUSE_BUTTONS[e.button]); };
    const mouseMove = (e) => { if (locked()) { moved[0] += e.movementX; moved[1] += e.movementY; } };
    const lockChange = () => { if (!locked()) for (const name of MOUSE_BUTTONS) held.delete(name); };
    const noMenu = (e) => e.preventDefault();
    const listeners = [[window, "keydown", down], [window, "keyup", up], [canvas, "click", click], [window, "mousedown", mouseDown],
                       [window, "mouseup", mouseUp], [window, "mousemove", mouseMove], [document, "pointerlockchange", lockChange],
                       [canvas, "contextmenu", noMenu]];
    for (const [on, kind, f] of listeners) on.addEventListener(kind, f);
    const letGo = () => {
        for (const [on, kind, f] of listeners) on.removeEventListener(kind, f);
        if (locked()) document.exitPointerLock();
    };

    // The keyboard, the mouse and the first gamepad are the controller in port 1 (buttons
    // add up; for each stick axis the larger push counts); a second gamepad is the one in
    // port 2, plugged in for as long as it is there.
    const gamepads = () => navigator.getGamepads().filter((p) => p && p.mapping === "standard");
    function sendInput() {
        const ports = [0, 1].map(() => ({ buttons: 0, sticks: [0, 0, 0, 0] }));
        let [x, y] = [0, 0];
        for (const k of held) {
            if (KEYS[k]) ports[0].buttons |= BIT[KEYS[k]];
            const way = STICK[k];
            if (way) { x += way === "right" ? 1 : way === "left" ? -1 : 0; y += way === "down" ? 1 : way === "up" ? -1 : 0; }
        }
        const axis = (at, by) => Math.max(-1, Math.min(1, at * MOUSE.spring + by * MOUSE.sensitivity));
        aim = [axis(aim[0], moved[0]), axis(aim[1], moved[1])];
        moved = [0, 0];
        ports[0].sticks = [raw(x), raw(y), raw(aim[0]), raw(aim[1])];
        gamepads().slice(0, 2).forEach((pad, port) => {
            pad.buttons.forEach((b, i) => { if (b.pressed && PAD[i]) ports[port].buttons |= BIT[PAD[i]]; });
            const sticks = pad.axes.slice(0, 4).map((v) => Math.max(-128, Math.min(127, Math.round(v * 127))));
            ports[port].sticks = ports[port].sticks.map((was, i) => (Math.abs(sticks[i] ?? 0) > Math.abs(was) ? sticks[i] : was));
        });
        input?.(ports);
        game.exports.ps2_set_pad(1, ports[0].buttons, ...ports[0].sticks);
        game.exports.ps2_set_pad2?.(gamepads().length > 1 ? 1 : 0, ports[1].buttons, ...ports[1].sticks);
    }

    // Rumble: what the game asks of each controller's motors (small motor in bit 8, large
    // motor's strength below it) goes to the gamepad, if it can vibrate. An effect has an
    // end, so a rumble that goes on is asked for again every half second. A game that has
    // stopped asks for nothing.
    const shaking = [{ want: 0, renew: 0 }, { want: 0, renew: 0 }];
    function sendRumble(now, quiet = false) {
        gamepads().slice(0, 2).forEach((pad, port) => {
            const motor = pad.vibrationActuator, was = shaking[port];
            const want = game.exited === null && !quiet ? game.exports.ps2_pad_rumble?.(port) ?? 0 : 0;
            if (!motor?.playEffect || (want === was.want && (!want || now < was.renew))) return;
            if (want) motor.playEffect("dual-rumble", { duration: 1000, weakMagnitude: want >> 8, strongMagnitude: (want & 255) / 255 });
            else motor.reset();
            shaking[port] = { want, renew: now + 500 };
        });
    }

    // The picture the game shows, onto the canvas. (A program that draws nothing has none.)
    const ctx = canvas.getContext("2d");
    function show() {
        const width = game.exports.ps2_frame_width?.() ?? 0, height = game.exports.ps2_frame_height?.() ?? 0;
        if (!width || !height) return;
        const picture = game.picture();
        if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
        // A game that draws for a wide TV says so (older games have no such export: 4:3).
        const shape = picture.wide ? "16 / 9" : "4 / 3";
        if (canvas.style.aspectRatio !== shape) canvas.style.aspectRatio = shape;
        ctx.putImageData(new ImageData(picture.rgba, width, height), 0, 0);
    }

    // The program has ended (it said so with a status, it panicked or crashed, or its frame
    // loop stopped): say so under the picture, which stays as the last frame left it.
    function ended() {
        try { sendRumble(performance.now()); show(); } catch { /* a crashed program may have no picture left to give */ }
        letGo();
        if (!state) return;
        if (game.error !== null) {
            state.textContent = `The program stopped with an error: ${game.error}`;
            state.title = game.error;
            state.className = "error";
        } else {
            state.textContent = game.exited === null ? "The program ended." : `The program ended (status ${game.exited}).`;
        }
    }

    // A PS2 runs at the TV's rate (PAL: 50 Hz), not the monitor's: run a frame whenever one is due.
    let due = performance.now();
    function tick(now) {
        if (stopped) return;
        const period = game.exports.ps2_frame_height?.() === 512 ? 20 : 1000 / 60;
        if (player.paused) due = now;
        else if (now >= due) {
            due = Math.max(due + period, now - period);     // late? skip ahead instead of bursting
            sendInput();
            const more = game.frame();
            if (!more) return ended();
            sendRumble(now);
            show();
        }
        requestAnimationFrame(tick);
    }
    player.pause = () => { player.paused = true; held.clear(); if (locked()) document.exitPointerLock(); try { sendRumble(performance.now(), true); } catch { /* nothing to quieten */ } };
    player.resume = () => { player.paused = false; };
    player.stop = () => {
        if (stopped) return;
        stopped = true;
        try { sendRumble(performance.now(), true); } catch { /* nothing to quieten */ }
        letGo();
    };
    // Before it starts: does a person play it, or may it play by itself (bevy_ps2::self_play)?
    game.exports.ps2_set_self_play?.(selfPlay ? 1 : 0);
    // A program without a frame loop does all it does in start().
    game.start();
    if (game.exited === null && game.exports.ps2_frame) requestAnimationFrame(tick);
    else ended();
    return player;
}
