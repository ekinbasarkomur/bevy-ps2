// Checks the gallery's highlighter (web/gallery/highlight.js) on the files named: with
// the tags taken away, what it made must be the file, character for character, and every
// token it found must be in the text where it says. Part of tools/gallery.py --self-test.
//
//   node tools/gallery-check.mjs <file>...
import { readFileSync } from "node:fs";
import { highlight, plain, tokens } from "../web/gallery/highlight.js";

const LANGUAGES = { rs: "rust", toml: "toml", py: "python", js: "javascript", mjs: "javascript", json: "json", gltf: "json", sh: "shell" };
let failed = 0, coloured = 0, characters = 0;
for (const file of process.argv.slice(2)) {
    const text = readFileSync(file, "utf8");
    const language = LANGUAGES[file.split(".").pop()] ?? "text";
    const markup = highlight(text, language);
    const back = plain(markup);
    const pieces = tokens(text, language);
    const lines = (markup.match(/<span class="line">/g) ?? []).length;
    // A file of n line feeds is n lines, and one more if text follows the last of them.
    const expected = text.split("\n").length - (text.endsWith("\n") ? 1 : 0) || 1;
    if (back !== text || pieces.map(([, piece]) => piece).join("") !== text || lines !== expected) {
        failed++;
        let at = 0;
        while (at < text.length && text[at] === back[at]) at++;
        console.log(`FAIL ${file}: ${back !== text ? `differs at character ${at} (line ${text.slice(0, at).split("\n").length})` : `${lines} lines made of ${expected}`}`);
    }
    coloured += pieces.filter(([kind]) => kind).length;
    characters += text.length;
}
// Rust's own awkward corners: each must come back whole and with the colour named.
const CASES = [
    ["let c = 'a'; fn f<'a>(x: &'a str) {}", "lifetime", "'a"],
    ["let s = r#\"a \"quoted\" // not a comment\"#; x", "string", "r#\"a \"quoted\" // not a comment\"#"],
    ["/* a /* nested */ comment */ let", "comment", "/* a /* nested */ comment */"],
    ["#[derive(Clone, Debug)]\nstruct A;", "attribute", "#[derive(Clone, Debug)]"],
    ["for i in 0..4 { x += 1.5e3_f32; }", "number", "1.5e3_f32"],
    ["let q = '\\''; let n = b\"\\\"\";", "string", "'\\''"],
    ["//! A header\nfn main() {}", "doc", "//! A header"],
    ["println!(\"{}\", a != b);", "macro", "println!"],
];
for (const [text, kind, piece] of CASES) {
    const found = tokens(text, "rust");
    if (plain(highlight(text, "rust")) !== text || !found.some(([k, p]) => k === kind && p === piece)) {
        failed++;
        console.log(`FAIL rust: ${JSON.stringify(text)} should have ${kind} ${JSON.stringify(piece)}; got ${JSON.stringify(found)}`);
    }
}
console.log(`gallery-check: ${process.argv.length - 2} files, ${characters} characters, ${coloured} coloured tokens, ${CASES.length} cases, ${failed} failed`);
process.exit(failed ? 1 : 0);
