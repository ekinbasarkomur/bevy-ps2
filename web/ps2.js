// Loads a game built for the web and gives it what the PS2 runtime expects.
// Used by the page (index.html) and by the Node test runner (tools/web-test.mjs).
//
// The game is a WebAssembly module. It imports three functions (module "ps2"):
//   ps2_print(ptr, len)   text output
//   ps2_exit(status)      the program is done (test result)
//   ps2_now_ms()          a clock
// and exports: ps2_main() to start, ps2_frame() to run one TV frame (Bevy apps),
// ps2_frame_pixels/width/height() for the picture, ps2_set_pad(...) for input.

// `files` maps a name to its bytes; the game reads them as `host:<name>`.
export async function load(bytes, { print = console.log, now = () => performance.now(), files = {} } = {}) {
    const game = { exited: null, exports: null };
    let line = "";
    const imports = {
        ps2: {
            ps2_print(ptr, len) {
                const text = new TextDecoder().decode(new Uint8Array(game.exports.memory.buffer, ptr, len));
                line += text;
                let end;
                while ((end = line.indexOf("\n")) >= 0) {
                    print(line.slice(0, end));
                    line = line.slice(end + 1);
                }
            },
            ps2_exit(status) { game.exited = status; },
            ps2_now_ms: now,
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

    // Runs `f`; a program that ends itself does so with a trap after calling ps2_exit.
    const guarded = (f) => {
        try { return f(); } catch (e) {
            if (game.exited === null) { game.exited = 101; print(`crashed: ${e}`); }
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
        return { width: w, height: h, rgba };
    };
    return game;
}
