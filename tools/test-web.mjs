import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createGame, readGameBytes } from "../target/site/engine.mjs";

const reference = readFileSync("target/web-reference.bin");
const html = execFileSync(process.platform === "win32" ? "python" : "python3", [
    "-c", "import sys, zipfile; sys.stdout.buffer.write(zipfile.ZipFile(sys.argv[1]).read('RustyEgg.html'))",
    "target/site/RustyEgg-Web.zip",
], { encoding: "utf8" });
const offline = html.match(/data:application\/gzip;base64,[A-Za-z0-9+/=]+/);
assert(offline, "Missing compressed offline game");
const wasm = Buffer.from(await readGameBytes(await fetch(offline[0])));
const hosted = await readGameBytes(new Response(readFileSync("target/site/rustyegg.wasm")));
assert.deepEqual(wasm, Buffer.from(hosted), "Offline and hosted Wasm differ");
const storage = new Map();
const load = () => createGame(wasm, () => ({
    getItem: key => storage.get(key),
    setItem: (key, data) => storage.set(key, data),
}), assert.fail);
// Exercise the entire generated opening before the separate Escape replay.
async function verifyLoader() {
    const { game } = await load();
    const runs = readFileSync("assets/intro.bin");
    const pcm = readFileSync("assets/intro.pcm");
    const pixels = new Uint32Array(640 * 512).fill(0xff000000);
    const expected = Buffer.from(pixels.buffer);
    let cursor = 0;
    for (let field = 0; field <= 1192; field++) {
        game.poll(field * 20);
        if (cursor < runs.length && runs.readUInt32LE(cursor) === field) {
            const count = runs.readUInt32LE(cursor + 4);
            cursor += 8;
            for (let i = 0; i < count; i++) {
                const run = runs.readUInt32LE(cursor);
                const start = run & 0xfffff;
                const rgb = run >>> 20;
                const rgba = 0xff000000 | ((rgb & 1) * 255) | ((rgb & 2) * 0x7f80) | ((rgb & 4) * 0x3fc000);
                pixels.fill(rgba, start, start + runs.readUInt32LE(cursor + 4));
                cursor += 8;
            }
        }
        const ptr = game.pixels();
        const actual = Buffer.from(game.memory.buffer, ptr, expected.length);
        assert(actual.equals(expected), "Loader frame mismatch at field " + field);
        if (field === 1192) {
            break;
        }
        for (let block = 0; block < 2; block++) {
            const audio = game.samples();
            const samples = new Float32Array(game.memory.buffer, audio, 480);
            for (let i = 0; i < samples.length; i++) {
                const index = field * 480 + block * 240 + (i >> 1);
                assert.equal(samples[i], pcm.readInt8(index) / 128, "Loader sample " + index);
            }
        }
        game.poll(field * 20 + 10);
    }
    assert.equal(cursor, runs.length);
    console.log("All 1,193 loader fields and 572,160 source samples match.");
}

await verifyLoader();
const {game, keys} = await load();
let offset = 0;

function compare(ptr, size, type, tick) {
    const bytes = Buffer.from(game.memory.buffer, ptr, size);
    assert(bytes.equals(reference.subarray(offset, offset + size)), type + " mismatch at " + tick * 10 + " ms");
    offset += size;
}

for (let tick = 0; tick < 1200; tick++) {
    game.key(keys.get("Escape"), tick === 80);
    game.key(keys.get("Space"), (tick >= 90 && tick < 100) || (tick >= 710 && tick < 740));
    game.key(keys.get("KeyS"), tick >= 130 && tick < 260);
    game.key(keys.get("Digit1"), tick >= 280 && tick < 430);
    game.key(keys.get("Period"), tick >= 610 && tick < 840);
    game.poll(tick * 10);
    compare(game.samples(), 480 * 4, "Audio", tick);
    if (tick % 50 === 0) {
        compare(game.pixels(), 640 * 512 * 4, "Frame", tick);
    }
}
assert.equal(offset, reference.length);
console.log("24 frames and 576,000 audio samples match the native replay.");

storage.set("RustyEgg.keys", "[Keys]\nRight=D\nLeft=A\nDown=S\nUp=W\nJump=Space\n");
const restored = (await load()).game;
restored.key(keys.get("Escape"), true);
restored.poll(0);
restored.clear_keys();
restored.key(keys.get("Space"), true);
restored.poll(10);
restored.poll(20);
assert.equal(restored.action(0), keys.get("KeyD"));
assert.equal(restored.action(3), keys.get("KeyW"));
