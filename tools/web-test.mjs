// Runs a web build as a test under Node: same protocol as tools/ps2-test.
// Prints the program's output, stops at "PS2TEST status=N" and exits with N
// (124 if no result within the frame limit). Usage: node web-test.mjs <game.wasm>
import { readFileSync } from "node:fs";
import { load } from "../web/ps2.js";

const file = process.argv[2];
if (!file) { console.error("usage: node web-test.mjs <game.wasm>"); process.exit(64); }

let status = null;
const print = (text) => {
    console.log(text);
    const match = /PS2TEST.*status=(\d+)/.exec(text);
    if (match && status === null) status = Number(match[1]);
};
const game = await load(readFileSync(file), { print });
game.start();
// A Bevy app keeps going one frame at a time; give it up to 60 s of game time at 50 Hz.
for (let frame = 0; status === null && frame < 3000 && game.frame(); frame++);
if (status === null && game.exited !== null) status = game.exited;

const name = file.split("/").pop();
if (status === 0) console.log(`web-test: PASS ${name}`);
else if (status === null) { console.log("web-test: no result (hang or crash)"); status = 124; }
else console.log(`web-test: FAIL status=${status}`);
process.exit(status);
