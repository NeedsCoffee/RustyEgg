import { createGame, readGameBytes } from "./engine.mjs";

// Keep one audio block per Rust service interval, even while output is suspended.
const pollMilliseconds = 10;
const sampleRate = 48000;
const framesPerPoll = sampleRate * pollMilliseconds / 1000;

const canvas = document.querySelector("canvas");
const screen = canvas.getContext("2d", { alpha: false });
const play = document.querySelector("#play");
const cover = document.querySelector("#cover");
const sound = document.querySelector("#sound");
const expand = document.querySelector("#expand");
const touch = document.querySelector("#touch");
const status = document.querySelector("#status");
const poster = new Image();
poster.onload = () => {
    if (!running && elapsed === 0) {
        screen.drawImage(poster, 0, 0, canvas.width, canvas.height);
    }
};
poster.src = "gameplay.png";

let running = false;
let elapsed = 0;
let origin = 0;
let timer;
let animation;
let audio;
let gain;
let nextSound = 0;
let muted = false;
const held = new Map();

function warn(message) {
    status.textContent = message;
    status.hidden = false;
}

function enableAudio() {
    try {
        if (!audio) {
            audio = new AudioContext({ latencyHint: "interactive" });
            gain = audio.createGain();
            gain.connect(audio.destination);
        }
        gain.gain.value = muted ? 0 : 1;
        audio.resume().catch(() => warn("Audio unavailable. You can still play silently."));
    } catch {
        warn("Audio unavailable. You can still play silently.");
    }
}

function scheduleAudio(game) {
    const ptr = game.samples();
    if (!audio || audio.state !== "running" || !gain) {
        return;
    }
    const buffer = audio.createBuffer(1, framesPerPoll, sampleRate);
    buffer.copyToChannel(new Float32Array(game.memory.buffer, ptr, framesPerPoll), 0);
    const source = audio.createBufferSource();
    source.buffer = buffer;
    source.connect(gain);
    if (nextSound <= audio.currentTime || nextSound > audio.currentTime + 0.1) {
        nextSound = audio.currentTime + 0.03;
    }
    source.start(nextSound);
    nextSound += buffer.duration;
}

function draw(game) {
    const ptr = game.pixels();
    const rgba = new Uint8ClampedArray(game.memory.buffer, ptr, 640 * 512 * 4);
    screen.putImageData(new ImageData(rgba, 640, 512), 0, 0);
}

function pause() {
    if (!running) {
        return;
    }
    running = false;
    clearTimeout(timer);
    cancelAnimationFrame(animation);
    held.clear();
    for (const button of touch.querySelectorAll(".held")) {
        button.classList.remove("held");
    }
    audio?.suspend().catch(() => warn("Could not suspend audio."));
    cover.hidden = false;
    play.textContent = "▶ Resume";
}

// Keep BBC input scans independent of monitor refresh. Avoid replaying a long
// browser stall with the last key held.
function run(game) {
    function tick() {
        const now = performance.now();
        if (now - origin - elapsed > 100) {
            origin = now - elapsed;
        }
        while (elapsed <= now - origin) {
            game.poll(elapsed);
            scheduleAudio(game);
            elapsed += pollMilliseconds;
        }
        timer = setTimeout(tick, origin + elapsed - performance.now());
    }
    function frame() {
        if (running) {
            if (game.frame_changed()) {
                draw(game);
            }
            animation = requestAnimationFrame(frame);
        }
    }
    origin = performance.now() - elapsed;
    tick();
    frame();
}

function connect({ game, keys }) {
    function press(source, index) {
        held.set(source, index);
        game.key(index, true);
    }
    // A touch and a physical key may still share the same game binding.
    function release(source) {
        const index = held.get(source);
        held.delete(source);
        if (index !== undefined && ![...held.values()].includes(index)) {
            game.key(index, false);
        }
    }
    window.addEventListener("keydown", event => {
        if (!running || event.metaKey || event.altKey || (event.ctrlKey && event.code !== "ControlLeft") || (event.shiftKey && event.code === "Tab")) {
            return;
        }
        const index = keys.get(event.code);
        if (index === undefined || event.target !== canvas) {
            return;
        }
        event.preventDefault();
        if (!event.repeat) {
            press(event.code, index);
        }
    });
    window.addEventListener("keyup", event => release(event.code));
    const touches = new Map();
    for (const button of touch.querySelectorAll("button")) {
        button.addEventListener("pointerdown", event => {
            event.preventDefault();
            if (!running) {
                return;
            }
            button.setPointerCapture(event.pointerId);
            button.classList.add("held");
            const index = button.dataset.key ? keys.get(button.dataset.key) : game.action(Number(button.dataset.action));
            // A tap can start and end between scans. Keep touch input visible
            // through a game step, or the longer high-score menu scan for S.
            const contact = { releaseAt: elapsed + (button.dataset.key === "KeyS" ? 300 : 50) };
            touches.set(event.pointerId, contact);
            press(contact, index);
        });
        button.addEventListener("lostpointercapture", event => {
            button.classList.remove("held");
            const contact = touches.get(event.pointerId);
            touches.delete(event.pointerId);
            if (contact) {
                setTimeout(() => release(contact), Math.max(0, contact.releaseAt - elapsed));
            }
        });
    }
    play.disabled = false;
    play.textContent = "▶ Play";
    play.onclick = () => {
        enableAudio();
        game.clear_keys();
        cover.hidden = true;
        touch.hidden = !matchMedia("(any-pointer: coarse)").matches;
        canvas.focus({ preventScroll: true });
        running = true;
        run(game);
    };
}

sound.onclick = () => {
    muted = !muted;
    sound.textContent = muted ? "Sound off" : "Sound on";
    sound.setAttribute("aria-pressed", String(!muted));
    if (running) {
        enableAudio();
        canvas.focus();
    }
};
expand.hidden = !document.fullscreenEnabled;
expand.onclick = async () => {
    try {
        if (document.fullscreenElement) {
            await document.exitFullscreen();
        } else {
            await document.querySelector("main").requestFullscreen();
        }
    } catch {
        warn("Full screen is unavailable in this browser.");
    }
};
document.addEventListener("fullscreenchange", () => {
    expand.textContent = document.fullscreenElement ? "Exit full screen" : "Full screen";
    if (running) {
        canvas.focus();
    }
});
window.addEventListener("blur", pause);
document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
        pause();
    }
});
try {
    const response = await fetch("rustyegg.wasm");
    if (!response.ok) {
        throw new Error("Game download failed (" + response.status + ")");
    }
    connect(await createGame(await readGameBytes(response), () => localStorage, warn));
} catch (error) {
    play.textContent = "Unavailable";
    warn("Could not load RustyEgg. Reload the page to retry.");
    console.error(error);
}
