// Runs a web build under Node and writes its picture as a PNG: the gallery's thumbnails
// (tools/gallery.py, docs/gallery.md), and the checks of its self-test.
//
//   node tools/gallery-shot.mjs <game.wasm> <out.png> [options]
//     --frames=N        the frame to take the picture at (default 150)
//     --last=N          if the picture is all one colour then, how far to go on looking
//                       for one that is not, trying every 30 frames (default 900)
//     --result          go on to the program's "PS2TEST status=N" line (3000 frames at
//                       most, as tools/web-test.mjs does) and report it
//     --file=NAME=TEXT  one more file for the program, with this text in it
//     --pad=N:BUTTONS:LX:LY:RX:RY   from frame N on, hold this on the controller
//
// The game's asset files are read as tools/web-test.mjs reads them: <game>.files.json
// next to the program names them. One line of JSON is printed: the frame the picture is
// from, its size, how many different colours it has, the status if the program reported
// one, whether it ended by itself, and what it printed. The exit status is 0 unless the program could not be loaded.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { deflateSync } from "node:zlib";
import { load } from "../web/ps2.js";

const [file, out, ...rest] = process.argv.slice(2);
if (!file || !out) { console.error("usage: node gallery-shot.mjs <game.wasm> <out.png> [--frames=N] [--last=N] [--result] [--file=NAME=TEXT] [--pad=N:B:LX:LY:RX:RY]"); process.exit(64); }
const options = { frames: 150, last: 900, result: false, pads: [] };
const files = {};
for (const option of rest) {
    const [key, ...value] = option.replace(/^--/, "").split("=");
    if (key === "frames" || key === "last") options[key] = Number(value[0]);
    else if (key === "result") options.result = true;
    else if (key === "file") files[value[0]] = new TextEncoder().encode(value.slice(1).join("="));
    else if (key === "pad") options.pads.push(value[0].split(":").map(Number));
    else { console.error(`unknown option ${option}`); process.exit(64); }
}

const list = file.replace(/\.wasm$/, ".files.json");
if (existsSync(list)) {
    for (const name of JSON.parse(readFileSync(list, "utf8"))) files[name] ??= readFileSync(join(dirname(file), name));
}
const sizes = file.replace(/\.wasm$/, ".memory.json");
const memory = existsSync(sizes) ? JSON.parse(readFileSync(sizes, "utf8")) : {};

let status = null;
const printed = [];
const print = (text) => {
    printed.push(text);
    const match = /PS2TEST.*status=(\d+)/.exec(text);
    if (match && status === null) status = Number(match[1]);
};
// The clock is the machine's, as in tools/web-test.mjs (some examples check how long their
// own work took), but it stands still while this script does work of its own between two
// frames: the game must not see the time a picture took to copy as a frame that was late.
let spent = 0, since = null;
const now = () => spent + (since === null ? 0 : performance.now() - since);
const timed = (f) => { since = performance.now(); try { return f(); } finally { spent += performance.now() - since; since = null; } };
const game = await load(readFileSync(file), { print, files, memory, now });

// A PNG file: 8 bits each of red, green, blue and alpha, rows unfiltered.
const CRC = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
const crc = (bytes) => { let c = 0xffffffff; for (const b of bytes) c = CRC[(c ^ b) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
function chunk(kind, data) {
    const body = Buffer.concat([Buffer.from(kind, "latin1"), data]);
    const head = Buffer.alloc(4), tail = Buffer.alloc(4);
    head.writeUInt32BE(data.length); tail.writeUInt32BE(crc(body));
    return Buffer.concat([head, body, tail]);
}
function png({ width, height, rgba }) {
    const header = Buffer.alloc(13);
    header.writeUInt32BE(width, 0); header.writeUInt32BE(height, 4); header.set([8, 6, 0, 0, 0], 8);
    const rows = Buffer.alloc((width * 4 + 1) * height);
    for (let y = 0; y < height; y++) rows.set(rgba.subarray(y * width * 4, (y + 1) * width * 4), y * (width * 4 + 1) + 1);
    return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(rows, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}
// How many different colours a picture has: 1 is a blank screen.
function colours(picture) {
    const seen = new Set(), words = new Uint32Array(picture.rgba.buffer, picture.rgba.byteOffset, picture.rgba.length / 4);
    for (const word of words) { seen.add(word); if (seen.size > 4096) break; }
    return seen.size;
}
const picture = () => (game.exports.ps2_frame_width?.() && game.exports.ps2_frame_height?.() ? game.picture() : null);

timed(() => game.start());
let frame = 0, taken = null, takenAt = 0;
const step = () => {
    for (const [from, buttons, ...sticks] of options.pads) if (frame >= from) game.exports.ps2_set_pad?.(1, buttons, ...sticks);
    frame += 1;
    return timed(() => game.frame());
};
let running = game.exited === null && !!game.exports.ps2_frame;
while (running && frame < options.frames) running = step();
// The picture stays as the last frame left it when a program ends before then.
const take = () => { try { taken = picture() ?? taken; takenAt = frame; } catch { /* a crashed program may have none left to give */ } };
take();
while (running && taken && colours(taken) < 2 && frame < options.last) {
    for (let i = 0; running && i < 30; i++) running = step();
    take();
}
if (options.result) while (running && status === null && frame < 3000) running = step();
if (status === null && game.exited !== null) status = game.exited;

if (taken) writeFileSync(out, png(taken));
console.log(JSON.stringify({
    frame: takenAt, width: taken?.width ?? 0, height: taken?.height ?? 0, wide: taken?.wide ?? false,
    colours: taken ? colours(taken) : 0, status, error: game.error, frames: frame, ended: game.exited !== null, printed,
}));
