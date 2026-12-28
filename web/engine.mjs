const decoder = new TextDecoder();
const encoder = new TextEncoder();
const slots = ["RustyEgg.keys", "RustyEgg.highscores"];

function keyboardCode(name) {
    if (/^[A-Z]$/.test(name)) {
        return "Key" + name;
    }
    if (/^Key\d$/.test(name)) {
        return "Digit" + name.at(-1);
    }
    return ({
        LeftShift: "ShiftLeft", LeftCtrl: "ControlLeft",
        Left: "ArrowLeft", Right: "ArrowRight", Up: "ArrowUp", Down: "ArrowDown",
        LeftBracket: "BracketLeft", RightBracket: "BracketRight",
    })[name] ?? name;
}

export async function readGameBytes(response) {
    // Only the offline data URL carries gzip bytes without HTTP decoding.
    if (response.url.startsWith("data:application/gzip;")) {
        const bytes = response.body.pipeThrough(new DecompressionStream("gzip"));
        return new Response(bytes).arrayBuffer();
    }
    return response.arrayBuffer();
}

export async function createGame(bytes, storage, warn) {
    const keys = new Map();
    // A Wasm allocation can replace memory.buffer between calls.
    function view(ptr, length) {
        return new Uint8Array(game.memory.buffer, ptr, length);
    }
    const { instance } = await WebAssembly.instantiate(bytes, {
        browser: {
            register_key(index, ptr, length) {
                keys.set(keyboardCode(decoder.decode(view(ptr, length))), index);
            },
            load(slot, ptr, capacity) {
                try {
                    const data = encoder.encode(storage().getItem(slots[slot]) ?? "");
                    if (data.length <= capacity) {
                        view(ptr, capacity).set(data);
                        return data.length;
                    }
                } catch {
                    warn("Browser storage unavailable. Keys and scores will last for this session only.");
                }
                return 0;
            },
            save(slot, ptr, length) {
                try {
                    storage().setItem(slots[slot], decoder.decode(view(ptr, length)));
                } catch {
                    warn("Could not save keys or scores in this browser.");
                }
            },
        },
    });
    const game = instance.exports;
    game.init();
    return { game, keys };
}
