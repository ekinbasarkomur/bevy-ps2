// Loads a game built for the web and gives it what the PS2 runtime expects.
// Used by the page (index.html) and by the Node test runner (tools/web-test.mjs).
//
// The game is a WebAssembly module. It imports these functions (module "ps2"):
//   ps2_print(ptr, len)   text output
//   ps2_exit(status)      the program is done (test result)
//   ps2_now_ms()          a clock
//   ps2_audio(ptr, n, hz) one frame of sound: n samples, for one speaker
//   ps2_store / ps2_stored_size / ps2_stored_read   files the game writes (saves)
// and exports: ps2_main() to start, ps2_frame() to run one TV frame (Bevy apps),
// ps2_frame_pixels/width/height() for the picture (ps2_frame_wide() for its shape, in
// games that can draw for a 16:9 TV), ps2_set_pad(...) for input
// (ps2_set_pad2(...) for a second controller), ps2_pad_rumble(port) for what the game
// asks of a controller's motors, ps2_set_ram_mb(n) and ps2_set_vram_mb(n) for more memory
// than a PS2 has, ps2_audio_pairs() for a frame of sound mixed for two speakers (games
// built since sounds can be panned have it), ps2_stored_name(ptr, len) to be told what is
// in storage.
//
// Deleting and listing saves needed no new import, so a page with an older copy of this
// file still loads newer games: a save is deleted by storing nothing under its name
// (ps2_store with a length of 0 and no address), and the names in storage are handed over through an
// export that an older page simply does not call.

// How a game ends, and how the page and the runner learn of it: it calls ps2_exit(status)
// (a finished test, a panic: status 101) and then stops with a trap, or it traps without
// a word (a crash). Either way `exited` of what load() returns holds the status from then
// on, frame() returns false, and `error` holds the panic's or the crash's message (null
// for a program that simply ended).
//
// `files` maps a name to its bytes; the game reads them as `host:<name>`.
// `audio(samples, rate, channels)` receives each frame's sound; leave it out for silence.
// `channels` is 1, or 2 when `samples` holds pairs (left, right).
// `storage` keeps what the game writes (its saves): anything with getItem and setItem,
// such as the browser's localStorage. Without one, saves last until the page is closed.
// With removeItem, a deleted save frees its room (without, an empty item stays); with
// keys() (or localStorage's own length and key(i)), saves from earlier visits can be listed.
// `memory` is for experiments: megabytes of RAM (`ram_mb`, a PS2 has 32) and of video
// memory (`vram_mb`, a PS2 has 4) to pretend the machine has; 0 or absent is a PS2's.
export async function load(bytes, { print = console.log, now = () => performance.now(), files = {}, audio = null, storage = null, memory = {} } = {}) {
    const kept = new Map();
    const store = storage ?? { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, value),
                               removeItem: (key) => kept.delete(key), keys: () => [...kept.keys()] };
    const text = (ptr, len) => new TextDecoder().decode(new Uint8Array(game.exports.memory.buffer, ptr, len));
    // Storage holds text: bytes are kept as two hex digits each.
    const stored = (ptr, len) => {
        const hex = store.getItem(`ps2:${text(ptr, len)}`);
        return hex === null ? null : Uint8Array.from(hex.match(/../g) ?? [], (pair) => parseInt(pair, 16));
    };
    const game = { exited: null, error: null, exports: null };
    let line = "";
    // A panic prints "PANIC: ..." (often more than one line) and then the test's result.
    const noted = (text) => {
        if (text.startsWith("PANIC: ")) game.error = text.slice(7);
        else if (game.error !== null && game.exited === null && !text.startsWith("PS2TEST")) game.error += " " + text;
        print(text);
    };
    const imports = {
        ps2: {
            ps2_print(ptr, len) {
                const text = new TextDecoder().decode(new Uint8Array(game.exports.memory.buffer, ptr, len));
                line += text;
                let end;
                while ((end = line.indexOf("\n")) >= 0) {
                    noted(line.slice(0, end));
                    line = line.slice(end + 1);
                }
            },
            ps2_exit(status) { game.exited = status; },
            // One frame of sound: `count` 16-bit samples at `rate` samples a second.
            // If the game mixed this frame for two speakers, it says where the `count`
            // pairs (left, right) are; what came as `ptr` is then the mean of the two.
            ps2_audio(ptr, count, rate) {
                if (!audio) return;
                const pairs = game.exports.ps2_audio_pairs?.() ?? 0;
                if (pairs) audio(new Int16Array(game.exports.memory.buffer, pairs, count * 2), rate, 2);
                else audio(new Int16Array(game.exports.memory.buffer, ptr, count), rate, 1);
            },
            ps2_now_ms: now,
            ps2_store(name, nameLen, data, dataLen) {
                const bytes = new Uint8Array(game.exports.memory.buffer, data, dataLen);
                const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
                try {
                    // Nothing, from no address: the game deletes the save. (Nothing from a
                    // real address is an empty file.)
                    if (dataLen === 0 && data === 0 && store.removeItem) store.removeItem(`ps2:${text(name, nameLen)}`);
                    else store.setItem(`ps2:${text(name, nameLen)}`, hex);
                    return 0;
                } catch { return -1; } // full, or not allowed
            },
            ps2_stored_size(name, nameLen) { return stored(name, nameLen)?.length ?? -1; },
            ps2_stored_read(name, nameLen, into) {
                const bytes = stored(name, nameLen);
                if (bytes) new Uint8Array(game.exports.memory.buffer, into, bytes.length).set(bytes);
            },
        },
    };
    const { instance } = await WebAssembly.instantiate(bytes, imports);
    game.exports = instance.exports;

    // Hand the files over before the game starts.
    const copyIn = (data) => {
        const at = game.exports.ps2_file_buffer(data.length);
        new Uint8Array(game.exports.memory.buffer, at, data.length).set(data);
        return at;
    };
    for (const [name, data] of Object.entries(files)) {
        const encoded = new TextEncoder().encode(name);
        game.exports.ps2_file_add(copyIn(encoded), encoded.length, copyIn(data), data.length);
    }

    // More memory than a PS2 has, if asked for: set before the game starts. (A game that
    // draws nothing has no video memory to set.)
    if (memory.ram_mb > 0) game.exports.ps2_set_ram_mb(memory.ram_mb);
    if (memory.vram_mb > 0) game.exports.ps2_set_vram_mb?.(memory.vram_mb);
    // Tell the game what is in storage from earlier visits, so that it can list its saves.
    if (game.exports.ps2_stored_name) {
        const keys = typeof store.keys === "function" ? store.keys()
            : typeof store.key === "function" ? Array.from({ length: store.length }, (_, i) => store.key(i)) : [];
        for (const key of keys) {
            if (!key?.startsWith("ps2:")) continue;
            const encoded = new TextEncoder().encode(key.slice(4));
            game.exports.ps2_stored_name(copyIn(encoded), encoded.length);
        }
    }

    // Runs `f`; a program that ends itself does so with a trap after calling ps2_exit.
    const guarded = (f) => {
        try { return f(); } catch (e) {
            if (game.exited === null) { game.exited = 101; game.error = `${e}`; print(`crashed: ${e}`); }
            return 0;
        }
    };
    game.start = () => guarded(() => game.exports.ps2_main());
    // One TV frame. False once the game has stopped or has no frame loop.
    game.frame = () => game.exited === null && !!game.exports.ps2_frame && guarded(() => game.exports.ps2_frame()) === 1;
    // The picture as RGBA bytes ready for a canvas (the GS's alpha is replaced by opaque).
    game.picture = () => {
        const [w, h] = [game.exports.ps2_frame_width(), game.exports.ps2_frame_height()];
        const src = new Uint8Array(game.exports.memory.buffer, game.exports.ps2_frame_pixels(), w * h * 4);
        const rgba = new Uint8ClampedArray(src);
        for (let i = 3; i < rgba.length; i += 4) rgba[i] = 255;
        // Whether a TV would show it at 16:9 (a game built before there was a choice: 4:3).
        return { width: w, height: h, rgba, wide: (game.exports.ps2_frame_wide?.() ?? 0) === 1 };
    };
    return game;
}

// Plays the game's sound through Web Audio: each frame's samples are scheduled right after
// the previous frame's. Browsers only allow sound after a key press or click, so nothing is
// heard until then.
export function webAudio() {
    let context = null, next = 0;
    const start = () => { context ??= new AudioContext(); context.resume(); };
    addEventListener("keydown", start);
    addEventListener("pointerdown", start);
    return (samples, rate, channels = 1) => {
        if (!context || context.state !== "running") return;
        const length = samples.length / channels;
        const buffer = context.createBuffer(channels, length, rate);
        for (let c = 0; c < channels; c++) {
            const channel = buffer.getChannelData(c);
            for (let i = 0; i < length; i++) channel[i] = samples[i * channels + c] / 32768;
        }
        const source = context.createBufferSource();
        source.buffer = buffer;
        source.connect(context.destination);
        // Keep a small lead over the clock; if we fell behind (tab in the background), restart it.
        next = Math.max(next, context.currentTime + 0.05);
        source.start(next);
        next += length / rate;
    };
}
