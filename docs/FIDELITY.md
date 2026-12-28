# Matching the BBC Micro Model B

The supplied BBC disk determined game behaviour. We compared the Rust
implementation with jsbeeb 3.4.0 running the B-DFS1.2 model. The comparison
targets this particular release. A hardware BBC Micro was not measured.

## What we reproduced

1. Read the DFS catalogue and extracted the sprite directory, packed masks,
   level records, palette and sound envelopes from CH_EGG.
2. Traced the BASIC handoff and the copy of &3000–&37FF to &0900–&10FF.
   Preserved the load-time state that affects later rounds.
3. Translated the reachable 6502 routines to Rust, preserving byte overflow,
   carry, stack behaviour, original movement order and collision priorities.
4. Recreated MODE 2 addressing, XOR drawing, text and palette handling.
   Compared the complete visible area against settled emulator frames.
5. Ported the BASIC opening to Rust and compared each field and sample.
   Separate crops keep boot text, the A&F artwork and instructions visible.
6. Implemented the MOS sound queue, envelopes, pitch conversion and sound
   chip counters. Compared register writes and waveforms independently.
7. Measured instruction costs, clock polling and interrupt delays, then
   compared elapsed time during gameplay, death, bonus counting and redraw.
8. Replayed inputs through all eight layouts. Tested difficulty changes,
   multiplayer rotation, name entry, held keys and level counter wrap.

## Version 1.1.0 comparisons

These are local, uncompressed build sizes in bytes. The middle column
isolates the effect of replacing the gameplay dispatcher after the
opening, display and sound changes. Toolchain and platform differences
can affect the exact sizes in published packages.

| Build | Before overhaul | Before dispatcher change | 1.1.0 |
| --- | ---: | ---: | ---: |
| Windows x64 release | 1,589,248 | 530,944 | 381,952 |
| Windows x64 compact | — | 435,200 | 309,248 |
| WebAssembly module | 1,185,644 | 296,186 | 140,291 |

The [renderer](../src/display.rs) caches packed BBC screen bytes and
expands only changed pixels. On Windows, [partial repaints](../src/repaint.rs)
group changes into strips eight source rows high. Resizing, unsupported
scales and large updates use a full repaint. The browser writes RGBA
directly and skips unchanged frames. The sound chip updates tone dividers
at transitions and register writes while preserving the 500 kHz filter
and sample accumulation order.

During development we compared the old and new dispatchers after each of
11,862 game steps on the recorded route through level 9's start. Game state
matched throughout. A 60-second WebAssembly comparison also matched every
pixel and redraw decision at 6,000 polls and all 2,880,000 audio samples.
These checks cover the replayed inputs. The block tests below run on every
test build.

The smaller dispatcher trades speed for space. In an isolated optimised
run, those steps took about 569 ms with the interpreter and 364 ms with
the previous dispatcher. This measures simulation time alone and excludes
window presentation and audio playback.

## Desktop differences

The original default controls remain available. Desktop mode allows WASD
by skipping the keyboard matrix clash test at &09BB. Duplicate assignments
and H remain blocked. Escape skips the opening. The game also supports
resizing and saves scores and key assignments per user. The original
keyboard check remains covered in the reference tests.

## Evidence in this checkout

`assets/` contains runtime inputs and two test-only opening captures.
`tests/fixtures/` contains the other
recorded comparison data, including raw audio so tests can compare every
sample. `tests/layouts.rs` independently decodes the original layout bytes.
The original disk, trace tools and intermediate disassemblies are archived
separately. Building or testing does not regenerate the fixtures.
The game and artwork originate from A&F Software. The MOS font, keyboard
table and reference captures came from the jsbeeb setup. This repository
does not grant redistribution rights to third-party material.

## Provenance

BBCB-ChuckieEgg.ssd SHA-256
`da34e9b7b2fda70ede334f2224887130fa4ca4fb14f854141cede380f5958597`

The DFS catalogue contains !BOOT (sector 2, 48 bytes), CHUCKIE (sector 3,
3536 bytes, load &1900, exec &8023) and CH_EGG (sector 17, 9984 bytes,
load &1100, exec &29AB).

The original extraction used Python and py65 1.2.0.
The game embeds selected data from the disk. The directory and sprite region
start at &1100 and end before &1902. The palette comes from &2B7D
through &2B8C and the three MOS envelopes from &2FD1 through &2FFA.
Level data starts at &33C0 on load and &0CC0 after relocation.

## Routine map

Addresses use BBC hexadecimal notation. For instance, search for `0x29dd=>` in the translated Rust to find the gameplay loop.

* &2DCA splits &50 into layout &5C (low three bits) and round &4D.
  &35 becomes nonzero after the first eight levels.
* &1B3B reads one of eight little-endian addresses. The five header bytes
  at &53..&57 count platforms, ladders, lift presence, grain and hens.
  Platform triples give row and inclusive horizontal bounds. Ladder
  triples give column and inclusive vertical bounds. An optional lift
  column precedes twelve egg pairs, grain pairs and five spawn pairs.
* &23C8 reads a 20 by 25 map at &0600, returning zero outside it.
  &23E0 writes without that guard. &1BC6 removes platform pixels at
  ladder intersections while retaining both flags. Eggs and grain
  overwrite the cell with an index in the upper nibble and flag 4 or 8.
* &19DB indexes four-byte width, height and address descriptors.
  &1902 XORs packed masks into MODE 2 memory. &1987 inverts Y and
  addresses eight-line bands of 640 bytes. &2B5F programs the palette.
* &2E9C places lifts at heights 8 and 90, then draws the large bird.
  &2EE5 overrides the hen count to zero in round one and five from
  round three. &2F2C places the player at (60,32).

## Native gameplay

The [native engine](../src/game/native.rs) covers the 676 blocks in the
original translation. It uses [named phases](../src/game/phase.rs)
and explicit destinations for keyboard polls, audio queue waits and
frame boundaries. Only the differential tests keep a return stack, map
phases to BBC program addresses and track registers and processor flags. The
random sequence depends on bit six of the feedback sum. The incoming
carry changes the accumulator snapshot but cannot reach that bit.

The [menu delay](../src/game/native/menu.rs) computes the first completed
step at the frame budget, including the longer step every 256 iterations
and the final return. A differential test checks this against individual
steps. [Control scans](../src/game/native/controls.rs) retain their index
across host frames, so a key change between polls affects only later keys.
The [timing calculations](../src/game/native/timing.rs) account for variable
costs such as scanning possible hen directions and comparing score digits.

The [typed game state](../src/game/state.rs) holds players, actors, tiles,
a Mode 2 framebuffer and keyboard bindings. The production build has no
BBC RAM image or byte-indexed game state. [Layouts, sprites and captions](../src/game/assets.rs)
are independent assets. Each sound event keeps the note and its offset in
milliseconds together. The replay test serialises the offsets first and the
notes second to preserve the original fingerprint.

The [actor schedule](../src/game/actors.rs) advances one slot per update.
Even an empty hen slot consumes its turn. The [countdown](../src/game/native/countdown.rs)
erases and redraws changed digits from right to left to preserve XOR drawing
and timing. Only regression builds add padding and a byte view for comparison
with the interpreter. The host uses `Game::screen`, `Game::key_character`
and `Game::binding` in place of raw offsets.

[Sprite drawing](../src/game/native/drawing.rs) combines packed bitmap rows with
the two interleaved pixels of Mode 2. Cycle charges and asset-specific
read costs preserve the original frame pacing and audio offsets.
[Player records](../src/game/player.rs) retain each player's lives,
level, score, bonus and collected items. The active turn keeps its own score
and bonus until the game saves the turn. [Ranking entries](../src/game/ranking.rs) preserve the eight
decimal digits and eight name bytes used by existing score files.

The shared random generator advances once per draw, including rejected hen
directions. Changing that order can affect later movement and demo levels.
[Movement](../src/game/native/movement.rs) resumes
after egg and grain sounds at separate continuations.

The [production integration test](../tests/production_route.rs) uses the
normal library without interpreter instrumentation. Its reference is a
pre-conversion replay of 11,862 host steps across 11,134 ticks. The FNV-1a
checksum covers each tick number, step duration, sound offset count,
offsets, new sound commands and complete framebuffer, including menu
and wait steps. The original 243,113,450-byte recording had SHA-256
`f1edbd2cc43620ba653f5da82f305fc793a68874e053bf2d7db6f3d5f84c9d0d`.

In library unit tests, each call to `Game::step` compares against a copy of its input state through
the compact interpreter. The comparison includes all RAM, the VDU state,
registers, clocks, sound commands and their offsets. To run independent
instances from boot to level nine and time just the simulation, use

```sh
cargo test --release --locked --lib compare_route_engines -- --ignored --nocapture
```

This measures elapsed time inside each engine. It excludes comparisons,
audio synthesis, window presentation and input preparation. The
[test-only procedural macro](../tests/oracle/bytecode.rs) generates the
interpreter when compiling the library unit tests.

### Native size and CPU comparison (historical)

| Measurement | First native build | Refactored native build |
| --- | ---: | ---: |
| Minimal Windows x64 executable | 159,744 bytes | 99,328 bytes |
| WebAssembly module | 124,495 bytes | 80,533 bytes |
| Simulation time across the route | 54.29 ms | 46.41 ms |
| Live process CPU, one logical core | 1.17% | 1.69% |
| Live process cycles | 313 million | 303 million |

The shared Rust changes brought Windows to 109,056 bytes. The existing
Win32 backend then reached 103,424 bytes with a native audio worker.
The abort-on-panic Win32 build uses a C entry point called by the system
CRT, bringing the executable to 97 KiB. The portable application keeps
Rust startup. Audio synthesis and the shared WASAPI rendering loop are
unchanged.

Both simulation tests used the same Rust compiler with size optimisation
and full LTO. Each independently matched the interpreter for 11,862 steps
and 11,134 ticks. Times are medians of three interleaved runs per build,
excluding the state comparisons. Use the paired figures above for the
refactor. Absolute times vary between benchmark sessions.

Live results used three 12-second intervals per build with an 800 × 640
window and 48 kHz stereo playback. The same input produced 396 updates
and identical final RAM hashes at tick 449. The first baseline interval
included 575,520 audio frames and the other five included 576,000.
CPU readings ranged from 0.52–1.82% before and 0.78–2.21% after.
This spread and the opposing changes in median CPU time and cycle count
leave the effect on whole-application CPU usage inconclusive.

The browser comparison verified 6,000 pixel buffers, 1,742 redraws,
2,880,000 audio samples and storage state against the first native build.
The Windows replay also matched byte for byte. Linux x64 and both macOS
engine targets were compile-checked only.

### First native comparison against 1d4f802

| Minimal release | Compact | Native |
| --- | ---: | ---: |
| Windows x64 executable | 100,864 bytes | 159,744 bytes |
| WebAssembly module | 69,499 bytes | 124,495 bytes |

The independent route comparison matched full state after 11,862 steps
covering 11,134 ticks. Median simulation time across three runs fell from
470.53 ms to 37.70 ms, about 12.5 times faster.

The 7,570-byte instruction stream was present in both compact binaries and
absent from both native builds. The browser comparison covered 6,000 polls,
including 1,742 redraws. Every pixel buffer, redraw decision, storage value
and all 2,880,000 audio samples agreed.

Three 12-second runs per Windows build used the same scripted input, an
800 × 640 window and 48 kHz stereo playback. All six runs presented 396
updates, submitted 576,000 audio frames and finished at tick 449 with the
same RAM hash. Process CPU time as a percentage of one logical core was
1.17–1.69% for the compact build and 0.91–2.99% for native. Medians were
1.30% and 1.43%. The spread prevents a reliable conclusion about a change
in whole-application CPU usage.

## Regression interpreter

[The test-only compiler](../tests/oracle/bytecode.rs) reads the straight-line Rust
translation in [logic.rs](../tests/oracle/logic.rs). Its input is the translator's
one-instruction-per-line format. Each distinct operation has a one-byte
opcode followed by its operands. Words are little endian. Cycle charges,
page-crossing penalties and flag updates stay in the shared operation.
The interpreter returns to [Game::step](../src/game.rs) at the same
continuations as the original dispatcher, including implicit fallthroughs.

Four sprite blocks (&192B, &1935, &193F and &194B) accounted for 79% of
the 26,817,605 dispatches on the recorded route. The compiler copies those
four match arms verbatim into the shared Rust dispatcher. Each still returns
to the game loop separately so cycle limits apply at the same boundaries.
The other 672 blocks use a 7,570-byte instruction stream, down from 7,638
bytes in 1.1.0. Only the test executable contains these blocks.

A shared lookup table expands pairs of one-byte address increments and
block lengths on first use. A zero length advances the address without
assigning a bytecode offset, covering gaps and directly compiled blocks.
The complete
original dispatcher is compiled only in tests, which compare every block
under all eight combinations of carry, zero and negative flags. Reachable
6502 instruction bytes remain cleared in data.bin.
Unit-test boot copies `assets/data.bin` into the first 12 KiB of the
comparison memory image. Stack offsets and flags
are retained for routines that unwind callers or preserve arithmetic flags.
The hand-written Layout implementation is an independent test of the
extraction and drawing rules. The playable application uses [native rules](GAMEPLAY.md)
and [typed layouts](../src/game/assets.rs).

| Address | Behaviour |
|---|---|
| &2C6F, &2D88 | Cycle attract screens, poll S and K, unwind the caller stack |
| &2B8D, &2BF1 | Poll number keys and set active and surviving player counts |
| &29DD, &1A3B | Scan hold, abort and five configurable keys into &60 |
| &1E63 | Subtract opposing directions, double vertical input, dispatch on &49 |
| &1F22, &1F81, &20D0, &20E3, &213E | Climb, update jump, start jump, fall and ride lifts |
| &0C38 | Gate movement sounds on motion and parity, vary pitch with state |
| &2374, &2407, &2F53, &2728 | Run the remaining updates in order, including collision and extra life processing |
| &1B10 | Wait for MOS clock to reach three centiseconds, then reset it |
| &29F5 | Death flag or unsigned Y below 17 takes precedence over zero eggs |
| &2A0A | Convert remaining bonus to score, then advance and restore player state |
| &2A3E | Save, play death sequence, decrement lives, check high score and rotate players |
| &277C, &28BE | Ten 16-byte records at &0430 with eight score digits and eight name bytes |
| &2E37 | Restore score and bonus from the player's 64-byte record at &0500 |

## BASIC opening

The Rust port targets the 3,536-byte CHUCKIE program on the disk above.
[The field scheduler](../src/intro.rs) selects the last visible change on each
poll. [MODE 7](../src/intro/text.rs) renders the boot text, separated mosaics
and instructions using the 6 by 10 character definitions from jsbeeb 3.4.0
(`teletext_data.js`, packed one byte per row in `assets/teletext.bin`).
[MODE 5](../src/intro/logo.rs) draws the A&F triangle fans, rings, lettering
and DATA-line rays. The original graphics units are projected at build time.
The scheduler includes partial draws and palette changes visible mid-field.

[Loader sound](../src/intro/audio.rs) applies the two BASIC envelopes to
the MOS pitch table and clocks the same 500 kHz chip as the game. The
1,426 bytes in `assets/loader-irq.bin` hold timing offsets for the low-byte
tone writes measured with jsbeeb after autoboot. Each offset is relative to
the start of its 5,000-sample IRQ plus 1,170 clocks (1,400 for the second
step of each note). The high byte follows 25 clocks later. The mixer
averages to 24 kHz and quantises to the original signed 8-bit levels.

The captures `assets/intro.bin` and `assets/intro.pcm` are test inputs only.
Tests compare all 1,193 displayed fields and the 572,160 samples used before
the instruction screen waits for Space. The remaining recorded tail was
never played. Escape jumps to the finished instructions.

Gameplay uses the extracted MODE 2
palette, 160 by 256 logical pixels and 4 by 2 integer scaling. The MOS
font comes from the first 768 bytes of jsbeeb's Model B OS ROM and the
key translation bytes from &F02B. The pitch probe invokes MOS SOUND
for each pitch and records the resulting tone divisor.

## Fidelity checklist

### Verified against the supplied disk in jsbeeb

* All eight layout decodes match the screen changes at &1CC2, map,
  spawn positions and egg count. This probe sets &5C and the cage flag.
* The final BASIC instructions and menu snapshots at &2C80, &2B94
  and &29CA match. All 327,680 RGB pixels of the settled gameplay
  capture match the 640 by 512 crop at (200,64).
* The input-only route collects 96 eggs and reaches level 9. At 11,134
  visits to &29DD the tests compare &20..&6F, &0400..&0427,
  &0600..&07FF and &3000..&7FFF. All compared bytes and all 6,107
  eight-byte SOUND requests agree. The emulator receives masks at
  &1E63 and Rust scans equivalent keys. No level, score or death flags
  are forced during this route.
* Additional captures cover 356 updates through death and respawn
  and 240 with different movement. A separate 35-snapshot test forces
  death and completion through level 34. The four-player late-round
  test seeds &50 with 8, 16, 24, 32 and 255 at &29CF, forces rotation
  after 100 updates when necessary and forces the last completion.
  All 264 snapshots match, including &50 wrapping to zero at &2A30.
  At &29AB, &0400 and &0401 contain 10 and 9. The round without
  hens preserves those values when entered directly.
* Short and held K traces check all six key settings and two rejected
  combinations. Holding K through the first scan assigns K to Up.
* With the recorded register timings, [the chip](../src/chip.rs) matches
  every one of 12,655,967 float samples at 500 kHz across two captures.
  chip-state.bin records the initial periods, counters, polarity and
  noise register at the first &29DD. Counters advance even when muted.

### Measured approximations

The generator counts instruction cycles including branch and page costs.
The scheduler models the &1B10 clock reset and interrupt overhead. From
the first &29DD to level 9, jsbeeb took 374.137501 seconds and Rust
scheduled 374.132 seconds. Maximum absolute drift was 13.086 ms.

The desktop loop waits before processing window events so the game reads
fresh key states after each 100 Hz poll. The BBC routine at &1A3B still
samples held keys once per movement update. A tap between scans can be
missed. A jump pressed and released during a fall is not saved for landing.
The replay measures simulation time independently of desktop polling and
display latency.

The bonus probe clears &39 at &29FF and measures the full countdown
and redraw separately. The tests allow 2 ms and 3 ms respectively.

[Sound scheduling](../src/audio.rs) services envelopes at 100 Hz. A duration
unit is five service ticks. The tone queue counts the active note among
six slots. The amplitude target includes the MOS bias at &080B.
Write offsets within the interrupt are measured estimates.

| Native sound comparison | Death and respawn | Alternate movement |
|---|---:|---:|
| SOUND requests | 198 | 108 |
| Chip writes in matching order | 679 | 415 |
| Largest write timing error | 0.292 ms | 0.204 ms |
| RMS sample error at 500 kHz | 0.022292 | 0.016391 |
| Reference RMS level | 0.044452 | 0.037080 |

A write crossing a counter reload can change phase for subsequent cycles.
Native playback therefore differs sample by sample. At 44.1, 48 and
96 kHz the RMS level difference was below 0.005 dB using the same
averaging on the reference. These measurements exclude device buffering.

### Unverified or limited

* Opening timing is calibrated to one jsbeeb autoboot. Host input latency,
  physical audio output, CRT effects and raster timing remain unverified.
  A live scan differed at 12 logical timer pixels during an update.
* High-score entry has a native regression test. The long replay excludes
  the high-score table and saved player records. Later rounds have seeded
  coverage. Only the first eight layouts have a complete input-only run.
* Preserved quirks include held K and the level counter wrap. There is
  no exhaustive inventory of original bugs or keyboard matrix interactions.

## Browser comparison

Both builds use the same Rust session, 100 Hz input polling schedule, BBC
key scan order, game step durations, loader, 640 × 512 renderer and sound
mixer. The browser copies the image to Canvas and schedules 10 ms blocks
of 48 kHz mono PCM through Web Audio. Its refresh rate does not set game speed.

The [web test](../tools/test-web.mjs) checks the complete opening against
the reference captures. A separate replay checks 24 full RGBA frames and all
576,000 audio samples against a native run over 12 seconds, including the
opening, Escape, menus, player selection, movement and jump input. It also
checks that saved controls are restored. This compares generated output
before the browser scales the picture or resamples the audio for the device.
Real input latency, audio delay and shortcuts reserved by the browser can
vary. The web version pauses on focus loss and discards stalls over 100 ms
to avoid advancing through a long interruption with stale input.
