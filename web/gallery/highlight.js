// Colours source code for the gallery's pages: Rust, and enough of TOML, Python and
// JavaScript for the files examples have beside their code. Written for this site; it
// knows what a token is, not what the code means.
//
// highlight(text, language) returns HTML: one <span class="line"> for each line, and in
// it <span class="t-..."> around what has a colour. Taking the tags away gives back the
// text exactly, character for character (tools/gallery-check.mjs checks that).

const RUST_KEYWORDS = new Set(("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut " +
    "pub ref return self Self static struct super trait true type unsafe use where while").split(" "));
const RUST_TYPES = new Set("bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64".split(" "));
const PYTHON_KEYWORDS = new Set(("and as assert async await break class continue def del elif else except False finally for from global if import in is " +
    "lambda None nonlocal not or pass raise return True try while with yield").split(" "));
const JS_KEYWORDS = new Set(("async await break case catch class const continue default delete do else export extends false finally for from function if " +
    "import in instanceof let new null of return static super switch this throw true try typeof undefined var void while yield").split(" "));

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

// Each tokenizer returns [class, text] pairs that together are the whole text.
function rust(text) {
    const out = [];
    const push = (kind, piece) => { if (piece) out.push([kind, piece]); };
    const word = /[A-Za-z_][A-Za-z0-9_]*/y, number = /\d[\d_]*(\.\d[\d_]*)?([eE][+-]?\d+)?(_?[iuf]\d+|usize|isize)?|0[xob][\da-fA-F_]+/y;
    let at = 0, plain = at;
    const flush = () => { push("", text.slice(plain, at)); };
    const take = (kind, end) => { flush(); push(kind, text.slice(at, end)); at = plain = end; };
    while (at < text.length) {
        const c = text[at], next = text[at + 1];
        if (c === "/" && next === "/") {
            let end = text.indexOf("\n", at);
            if (end < 0) end = text.length;
            take(text[at + 2] === "/" || text[at + 2] === "!" ? "doc" : "comment", end);
        } else if (c === "/" && next === "*") {
            // Block comments nest in Rust.
            let depth = 1, end = at + 2;
            while (end < text.length && depth > 0) {
                if (text.startsWith("/*", end)) { depth++; end += 2; } else if (text.startsWith("*/", end)) { depth--; end += 2; } else end++;
            }
            take("comment", end);
        } else if (c === '"' || ((c === "b" || c === "c") && next === '"')) {
            let end = at + (c === '"' ? 1 : 2);
            while (end < text.length && text[end] !== '"') end += text[end] === "\\" ? 2 : 1;
            take("string", Math.min(end + 1, text.length));
        } else if ((c === "r" || ((c === "b" || c === "c") && next === "r")) && /^[bc]?r#*"/.test(text.slice(at, at + 40))) {
            // A raw string ends at a quote followed by as many # as it began with.
            const open = /^[bc]?r(#*)"/.exec(text.slice(at, at + 40));
            const close = text.indexOf('"' + open[1], at + open[0].length);
            take("string", close < 0 ? text.length : close + 1 + open[1].length);
        } else if (c === "'") {
            // A character ('a', '\n', '\u{1F600}') or a lifetime ('a).
            const char = /'(\\(u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|.)|[^\\'\n])'/y;
            char.lastIndex = at;
            const found = char.exec(text);
            if (found) take("string", at + found[0].length);
            else {
                word.lastIndex = at + 1;
                const name = word.exec(text);
                if (name) take("lifetime", at + 1 + name[0].length); else at++;
            }
        } else if (c === "#" && (next === "[" || (next === "!" && text[at + 2] === "["))) {
            // An attribute, to its closing bracket; a string inside may hold brackets.
            let end = text.indexOf("[", at) + 1, depth = 1;
            while (end < text.length && depth > 0) {
                if (text[end] === '"') { end++; while (end < text.length && text[end] !== '"') end += text[end] === "\\" ? 2 : 1; }
                else if (text[end] === "[") depth++;
                else if (text[end] === "]") depth--;
                end++;
            }
            take("attribute", Math.min(end, text.length));
        } else if (/[A-Za-z_]/.test(c)) {
            word.lastIndex = at;
            const name = word.exec(text)[0], end = at + name.length;
            if (RUST_KEYWORDS.has(name)) take("keyword", end);
            else if (RUST_TYPES.has(name)) take("type", end);
            else if (text[end] === "!" && text[end + 1] !== "=") take("macro", end + 1);
            else if (/^[A-Z][A-Z0-9_]+$/.test(name)) take("constant", end);
            else if (/^[A-Z]/.test(name)) take("type", end);
            else if (text[end] === "(") take("function", end);
            else at = end;
        } else if (/\d/.test(c)) {
            number.lastIndex = at;
            const found = /0[xob]/.test(text.slice(at, at + 2)) ? /0[xob][\da-fA-F_]+(_?[iu]\d+|usize|isize)?/y : number;
            found.lastIndex = at;
            const digits = found.exec(text);
            // "1..4" is two numbers and a range, not "1." and ".4".
            let end = at + (digits ? digits[0].length : 1);
            if (digits && /^\d[\d_]*\.$/.test(text.slice(at, end))) end--;
            take("number", end);
        } else at++;
    }
    flush();
    return out;
}

// Comments from a mark to the end of the line, quoted strings, words from a list, numbers.
function simple(text, { comment, keywords = new Set(), triple = false, headings = false, blocks = false, templates = false }) {
    const out = [];
    const push = (kind, piece) => { if (piece) out.push([kind, piece]); };
    const word = /[A-Za-z_][A-Za-z0-9_-]*/y, number = /\d[\w.]*/y;
    let at = 0, plain = 0;
    const take = (kind, end) => { push("", text.slice(plain, at)); push(kind, text.slice(at, end)); at = plain = end; };
    while (at < text.length) {
        const c = text[at];
        const lineStart = at === 0 || text[at - 1] === "\n";
        if (text.startsWith(comment, at)) {
            let end = text.indexOf("\n", at);
            take("comment", end < 0 ? text.length : end);
        } else if (blocks && text.startsWith("/*", at)) {
            const end = text.indexOf("*/", at + 2);
            take("comment", end < 0 ? text.length : end + 2);
        } else if (triple && (text.startsWith('"""', at) || text.startsWith("'''", at))) {
            const end = text.indexOf(text.slice(at, at + 3), at + 3);
            take("string", end < 0 ? text.length : end + 3);
        } else if (c === '"' || c === "'" || (templates && c === "`")) {
            let end = at + 1;
            while (end < text.length && text[end] !== c && (text[end] !== "\n" || c === "`")) end += text[end] === "\\" ? 2 : 1;
            take("string", Math.min(end + (text[end] === c ? 1 : 0), text.length));
        } else if (headings && lineStart && c === "[") {
            let end = text.indexOf("\n", at);
            take("attribute", end < 0 ? text.length : end);
        } else if (/[A-Za-z_]/.test(c)) {
            word.lastIndex = at;
            const name = word.exec(text)[0], end = at + name.length;
            if (keywords.has(name)) take("keyword", end);
            else if (headings && /^[ \t]*=/.test(text.slice(end, end + 8)) && /^[ \t]*$/.test(text.slice(text.lastIndexOf("\n", at) + 1, at))) take("function", end);
            else at = end;
        } else if (/\d/.test(c)) {
            number.lastIndex = at;
            take("number", at + number.exec(text)[0].length);
        } else at++;
    }
    push("", text.slice(plain));
    return out;
}

const TOKENIZERS = {
    rust,
    toml: (text) => simple(text, { comment: "#", keywords: new Set(["true", "false"]), headings: true }),
    python: (text) => simple(text, { comment: "#", keywords: PYTHON_KEYWORDS, triple: true }),
    shell: (text) => simple(text, { comment: "#" }),
    javascript: (text) => simple(text, { comment: "//", keywords: JS_KEYWORDS, blocks: true, templates: true }),
    json: (text) => simple(text, { comment: "\u0000", keywords: new Set(["true", "false", "null"]) }),
};

// The tokens of `text`, or the text as one piece for a language without colours.
export function tokens(text, language) {
    return (TOKENIZERS[language] ?? ((plain) => [["", plain]]))(text);
}

export function highlight(text, language) {
    // A token that goes over several lines (a block comment, a long string) is cut at
    // each line's end, so that every line is one element of its own.
    let line = "";
    const lines = [];
    const close = () => { lines.push(`<span class="line">${line}\n</span>`); line = ""; };
    for (const [kind, piece] of tokens(text, language)) {
        const parts = piece.split("\n");
        parts.forEach((part, i) => {
            if (i > 0) close();
            if (part) line += kind ? `<span class="t-${kind}">${escape(part)}</span>` : escape(part);
        });
    }
    // The last line has no line feed after it, unless the file ends with one.
    if (line || !text) lines.push(`<span class="line">${line}</span>`);
    return lines.join("");
}

// What the tags were put around: for the check that nothing was lost.
export function plain(markup) {
    return markup.replace(/<[^>]+>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&");
}

// Colours the code samples of a piece of rendered Markdown (the guides, an example's
// header): every <pre class="snippet" data-language="..."> under `root`.
export function colourSnippets(root) {
    for (const sample of root.querySelectorAll("pre.snippet")) {
        const markup = tokens(sample.textContent, sample.dataset.language)
            .map(([kind, piece]) => (kind ? `<span class="t-${kind}">${escape(piece)}</span>` : escape(piece))).join("");
        sample.innerHTML = markup;
    }
}
