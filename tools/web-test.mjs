// Runs a web build as a test under Node: same protocol as tools/ps2-test.
// Prints the program's output, stops at "PS2TEST status=N" and exits with N
// (124 if no result within the frame limit). Usage: node web-test.mjs <game.wasm>
// PS2_RAM_MB and PS2_VRAM_MB in the environment work as for a PC build.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { load } from "../web/ps2.js";

const file = process.argv[2];
if (!file) { console.error("usage: node web-test.mjs <game.wasm>"); process.exit(64); }

let status = null;
const print = (text) => {
    console.log(text);
    const match = /PS2TEST.*status=(\d+)/.exec(text);
    if (match && status === null) status = Number(match[1]);
};
// Asset files listed by ./x next to the game.
const files = {};
const list = file.replace(/\.wasm$/, ".files.json");
if (existsSync(list)) {
    for (const name of JSON.parse(readFileSync(list, "utf8"))) files[name] = readFileSync(join(dirname(file), name));
}
// More memory than a PS2 has, for experiments: the sizes the game names in its Cargo.toml
// (./x writes them next to the game), unless the environment names some, as on a PC.
const sizes = file.replace(/\.wasm$/, ".memory.json");
const memory = existsSync(sizes) ? JSON.parse(readFileSync(sizes, "utf8")) : {};
for (const [key, variable] of [["ram_mb", "PS2_RAM_MB"], ["vram_mb", "PS2_VRAM_MB"]]) {
    if (process.env[variable] !== undefined) memory[key] = Number(process.env[variable]);
}
const game = await load(readFileSync(file), { print, files, memory });
game.start();
// A Bevy app keeps going one frame at a time; give it up to 60 s of game time at 50 Hz.
for (let frame = 0; status === null && frame < 3000 && game.frame(); frame++);
if (status === null && game.exited !== null) status = game.exited;

const name = file.split("/").pop();
if (status === 0) console.log(`web-test: PASS ${name}`);
else if (status === null) { console.log("web-test: no result (hang or crash)"); status = 124; }
else console.log(`web-test: FAIL status=${status}`);
process.exit(status);
