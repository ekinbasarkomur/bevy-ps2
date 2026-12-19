// The book's pages (docs/ of the gallery, written by tools/gallery.py, docs/gallery.md).
// A page reads without this script: its sidebar, its headings and the links to the pages
// before and after it are written into it. This adds the code colours, a copy button on
// each code sample, a link on each heading, the search, and the mark in the list of the
// page's headings that follows the reading.
import { colourSnippets } from "./highlight.js";

const $ = (id) => document.getElementById(id);
const element = (kind, className, text) => { const e = document.createElement(kind); if (className) e.className = className; if (text !== undefined) e.textContent = text; return e; };
const text = $("text");

// --- Code samples: colours and a copy button ---------------------------------------------
colourSnippets(text);
async function copy(words) {
    try {
        await navigator.clipboard.writeText(words);
    } catch {
        // A page served over plain http has no clipboard API: the old way.
        const area = document.body.appendChild(element("textarea"));
        area.value = words;
        area.select();
        document.execCommand("copy");
        area.remove();
    }
}
for (const sample of text.querySelectorAll("pre.snippet")) {
    const box = element("div", "snippet-box");
    sample.replaceWith(box);
    box.append(sample);
    const button = box.appendChild(element("button", "copy", "Copy"));
    button.type = "button";
    button.title = "Copy this code";
    button.onclick = async () => {
        await copy(sample.textContent);
        button.textContent = "Copied";
        setTimeout(() => (button.textContent = "Copy"), 1500);
    };
}

// --- A link on each heading, for sharing a section -------------------------------------
for (const heading of text.querySelectorAll("h2[id], h3[id], h4[id]")) {
    const link = heading.appendChild(element("a", "anchor", "#"));
    link.href = `#${heading.id}`;
    link.setAttribute("aria-label", "Link to this section");
}

// --- The sidebar: the open page in view; on a phone, closed after a choice ------------------
const sidebar = document.querySelector(".sidebar");
const here = sidebar?.querySelector("a.here");
if (here) sidebar.scrollTop = here.offsetTop - sidebar.clientHeight / 3;
sidebar?.addEventListener("click", (event) => { if (event.target.closest("a")) $("menu").checked = false; });

// --- "On this page": the section being read is marked -------------------------------------
const tocLinks = [...document.querySelectorAll(".toc a")];
if (tocLinks.length) {
    const targets = tocLinks.map((link) => document.getElementById(decodeURIComponent(link.hash.slice(1))));
    let queued = false;
    const mark = () => {
        queued = false;
        let open = 0;
        targets.forEach((target, i) => { if (target && target.getBoundingClientRect().top < 120) open = i; });
        tocLinks.forEach((link, i) => link.classList.toggle("here", i === open));
    };
    addEventListener("scroll", () => { if (!queued) { queued = true; requestAnimationFrame(mark); } }, { passive: true });
    mark();
}

// --- The search ----------------------------------------------------------------------------
// The index (docs/search.js) has an entry per heading of every page: the page, its title,
// the heading and the first words under it. It is loaded the first time the box is used.
const input = $("search"), results = $("results");
let index = null, found = [], chosen = -1;
function loadIndex() {
    index ??= new Promise((resolve, reject) => {
        const script = element("script");
        script.src = new URL("docs/search.js", import.meta.url);
        script.onload = () => resolve(window.bookIndex);
        script.onerror = () => reject(new Error("the search index (docs/search.js) did not load"));
        document.head.append(script);
    });
    return index;
}
const escape = (words) => words.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
function marked(words, terms) {
    let markup = escape(words);
    for (const term of terms) markup = markup.replace(new RegExp(`(${escape(term).replace(/[.*+?^${}()|[\]\\]/g, "\\$&")})`, "gi"), "\u0001$1\u0002");
    return markup.replace(/\u0001/g, "<mark>").replace(/\u0002/g, "</mark>");
}
function snippet(words, terms) {
    const lower = words.toLowerCase();
    const at = Math.min(...terms.map((term) => { const i = lower.indexOf(term); return i < 0 ? Infinity : i; }));
    if (!isFinite(at)) return words.slice(0, 140);
    const start = Math.max(0, words.lastIndexOf(" ", Math.max(0, at - 50)));
    return (start > 0 ? "… " : "") + words.slice(start, start + 160).trim() + (start + 160 < words.length ? " …" : "");
}
function score(entry, terms) {
    const title = entry.t.toLowerCase(), heading = entry.h.toLowerCase(), words = entry.x.toLowerCase();
    let total = 0;
    for (const term of terms) {
        const start = new RegExp(`(^|[^a-z0-9])${term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`);
        if (heading.includes(term)) total += start.test(heading) ? 12 : 8;
        else if (title.includes(term)) total += start.test(title) ? 7 : 5;
        else if (words.includes(term)) total += start.test(words) ? 2 : 1;
        else return 0;
    }
    return total + (entry.a ? 0 : 1);
}
async function search() {
    const terms = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    if (!terms.length) { results.hidden = true; return; }
    let entries;
    try {
        entries = await loadIndex();
    } catch (error) {
        results.replaceChildren(element("p", "none", error.message));
        results.hidden = false;
        return;
    }
    found = entries.map((entry) => [score(entry, terms), entry]).filter(([points]) => points > 0)
        .sort((a, b) => b[0] - a[0]).slice(0, 40).map(([, entry]) => entry);
    chosen = found.length ? 0 : -1;
    results.replaceChildren();
    if (!found.length) results.append(element("p", "none", `Nothing found for “${input.value.trim()}”.`));
    found.forEach((entry, i) => {
        const link = results.appendChild(element("a", i === chosen ? "result chosen" : "result"));
        link.href = new URL(`docs/${entry.p}${entry.a ? `#${entry.a}` : ""}`, import.meta.url);
        const where = link.appendChild(element("span", "where"));
        where.innerHTML = entry.a ? `${marked(entry.t, terms)} › <b>${marked(entry.h, terms)}</b>` : `<b>${marked(entry.t, terms)}</b> <span class="category">${escape(entry.c)}</span>`;
        if (entry.x) link.appendChild(element("span", "words")).innerHTML = marked(snippet(entry.x, terms), terms);
    });
    results.hidden = false;
}
function choose(step) {
    const links = results.querySelectorAll("a.result");
    if (!links.length) return;
    chosen = (chosen + step + links.length) % links.length;
    links.forEach((link, i) => link.classList.toggle("chosen", i === chosen));
    links[chosen].scrollIntoView({ block: "nearest" });
}
input.addEventListener("input", search);
input.addEventListener("focus", () => { loadIndex().catch(() => {}); if (input.value.trim()) search(); });
input.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown") { event.preventDefault(); choose(1); }
    else if (event.key === "ArrowUp") { event.preventDefault(); choose(-1); }
    else if (event.key === "Enter") { event.preventDefault(); const link = results.querySelectorAll("a.result")[chosen]; if (link) location.href = link.href; }
    else if (event.key === "Escape") { results.hidden = true; input.blur(); }
});
document.addEventListener("keydown", (event) => {
    const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName) || document.activeElement?.isContentEditable;
    if (event.key === "/" && !typing && !event.ctrlKey && !event.metaKey) { event.preventDefault(); input.focus(); input.select(); }
});
document.addEventListener("click", (event) => { if (!event.target.closest(".search")) results.hidden = true; });
// A link to a heading of the page that is open: the results close.
results.addEventListener("click", () => { results.hidden = true; });
