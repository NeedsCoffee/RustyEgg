import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createGame } from "../target/site/engine.mjs";

const reference = readFileSync("target/web-reference.bin");
const wasm = readFileSync("target/site/rustyegg.wasm");
const storage = new Map();
const load = () => createGame(wasm, () => ({
    getItem: key => storage.get(key),
    setItem: (key, data) => storage.set(key, data),
}), assert.fail);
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
