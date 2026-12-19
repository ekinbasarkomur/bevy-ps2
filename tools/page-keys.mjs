// Checks the page's keyboard and mouse without a browser: runs web/player.js under Node
// with a stand-in for the page, presses keys and mouse buttons, moves the mouse, and
// checks what the game is sent each frame (ps2_set_pad) and what the page keeps from the
// browser. Pointer Lock is pretended; how the mouse feels needs a person.
//
//   ./x web menu && node tools/page-keys.mjs menu      (any game built for the web)
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const repo = join(dirname(fileURLToPath(import.meta.url)), "..");
const name = process.argv[2] ?? "menu";
const dir = join(repo, "target/web/debug");
const listeners = new Map();
const on = (who) => ({
    addEventListener: (kind, f) => listeners.set(`${who}:${kind}`, f),
    removeEventListener: (kind) => listeners.delete(`${who}:${kind}`),
});
const win = on("window");
globalThis.addEventListener = win.addEventListener;
globalThis.removeEventListener = win.removeEventListener;
globalThis.window = globalThis;
const canvas = { ...on("canvas"), width: 0, height: 0, style: {}, getContext: () => ({ putImageData() {} }),
                 requestPointerLock() { doc.pointerLockElement = canvas; fire("document:pointerlockchange", {}); return Promise.resolve(); } };
const doc = { ...on("document"), pointerLockElement: null, exitPointerLock() { doc.pointerLockElement = null; fire("document:pointerlockchange", {}); } };
globalThis.document = doc;
globalThis.ImageData = class { constructor() {} };
Object.defineProperty(globalThis, "navigator", { value: { getGamepads: () => [] }, configurable: true });
Object.defineProperty(globalThis, "localStorage", { value: { getItem: () => null, setItem() {}, removeItem() {} }, configurable: true });
let rafs = [];
globalThis.requestAnimationFrame = (f) => rafs.push(f);
globalThis.fetch = async (url) => {
    try { const data = readFileSync(join(dir, url)); return { ok: true, json: async () => JSON.parse(data), arrayBuffer: async () => data.buffer.slice(data.byteOffset, data.byteOffset + data.length) }; }
    catch { return { ok: false }; }
};
function fire(key, e) { const f = listeners.get(key); if (f) f({ preventDefault() { e.prevented = true; }, ...e, }); return e; }
const { play } = await import(join(repo, "web/player.js"));
let sent = null, asked = [];
const printed = [];
const player = await play({ name, canvas, print: (t) => printed.push(t), onSelfPlay: (v) => asked.push(v) });
const real = player.game.exports.ps2_set_pad;
// What the page sends, noted on its way to the game. (A module's exports cannot be changed:
// the player is handed a copy.)
const plain = Object.assign({}, player.game.exports); plain.ps2_set_pad = (...a) => { sent = a; return real(...a); }; player.game.exports = plain;
let now = performance.now() + 1000;
function frame() { now += 20; const r = rafs; rafs = []; for (const f of r) f(now); }
let fails = 0;
const expect = (what, got, want) => { const ok = JSON.stringify(got) === JSON.stringify(want); if (!ok) fails++; console.log(`${ok ? "ok  " : "FAIL"} ${what}: ${JSON.stringify(got)}${ok ? "" : ` want ${JSON.stringify(want)}`}`); };
const key = (kind, code, extra = {}) => { const e = { code, ...extra }; fire(`window:${kind}`, e); return e; };
frame(); frame();
expect("nothing held", sent, [1, 0, 0, 0, 0, 0]);
const space = key("keydown", "Space"); frame();
expect("Space is cross, the page's scrolling stopped", [sent[1], !!space.prevented], [0x4000, true]);
key("keyup", "Space");
key("keydown", "KeyW"); key("keydown", "KeyD"); frame();
expect("W+D: the left stick's corner, no d-pad", sent, [1, 0, 127, -127, 0, 0]);
key("keyup", "KeyW"); key("keyup", "KeyD");
for (const [code, bit] of [["KeyC", 0x8000], ["KeyV", 0x2000], ["KeyF", 0x1000], ["KeyQ", 0x400], ["KeyE", 0x800], ["ShiftLeft", 0x2], ["Enter", 0x8], ["Tab", 0x1], ["ArrowUp", 0x10]]) {
    const e = key("keydown", code); frame(); expect(`${code}`, [sent[1], !!e.prevented], [bit, true]); key("keyup", code);
}
const ctrl = key("keydown", "KeyF", { ctrlKey: true }); frame();
expect("Ctrl+F is the browser's", [sent[1], !!ctrl.prevented], [0, false]);
// Mouse before the pointer is taken: nothing.
fire("window:mousedown", { button: 0 }); frame();
expect("a click before the pointer is the game's presses nothing", sent[1], 0);
fire("window:mouseup", { button: 0 });
fire("canvas:click", {});
expect("a click takes the pointer", doc.pointerLockElement === canvas, true);
fire("window:mousedown", { button: 0 }); fire("window:mousedown", { button: 2 }); fire("window:mousedown", { button: 1 }); frame();
expect("mouse buttons: R2, L2, R3", sent[1], 0x200 | 0x100 | 0x4);
for (const b of [0, 1, 2]) fire("window:mouseup", { button: b });
const menu = fire("canvas:contextmenu", {}); expect("no context menu over the picture", !!menu.prevented, true);
for (let i = 0; i < 30; i++) { fire("window:mousemove", { movementX: 16, movementY: 0 }); frame(); }
expect("steady 16 px a frame: right stick all the way", [sent[4], sent[5]], [127, 0]);
fire("window:mousemove", { movementX: 0, movementY: 8 }); frame();
expect("one move down", [sent[4], sent[5]], [63, 32]);
for (let i = 0; i < 8; i++) frame();
expect("the mouse stops: back to the centre", [sent[4], sent[5]], [0, 0]);
doc.exitPointerLock();
fire("window:mousemove", { movementX: 50, movementY: 0 }); frame();
expect("Esc (pointer given back): the mouse moves nothing", sent[4], 0);
const f1 = key("keydown", "F1"); expect("F1 asks for self-play", [asked, !!f1.prevented], [[true], true]);
console.log(fails ? `page-keys: ${fails} FAILED` : "page-keys: all passed");
player.stop();
process.exit(fails ? 1 : 0);
