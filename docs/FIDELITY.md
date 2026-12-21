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
5. Replayed the BASIC opening using changed pixel runs and recorded audio.
   Separate crops keep boot text, the A&F artwork and instructions visible.
6. Implemented the MOS sound queue, envelopes, pitch conversion and sound
   chip counters. Compared register writes and waveforms independently.
7. Measured instruction costs, clock polling and interrupt delays, then
   compared elapsed time during gameplay, death, bonus counting and redraw.
8. Replayed inputs through all eight layouts. Tested difficulty changes,
   multiplayer rotation, name entry, held keys and level counter wrap.

## Desktop differences

The original default controls remain available. Desktop mode allows WASD
by skipping the keyboard matrix clash test at &09BB. Duplicate assignments
and H remain blocked. Escape skips the opening. The game also supports
resizing and saves scores and key assignments per user. The original
keyboard check remains covered in the reference tests.

## Evidence in this checkout

`assets/` contains the runtime inputs. `tests/fixtures/` contains the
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
The release program embeds data only. The directory and sprite region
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

## Native translation

The release uses [generated Rust](../src/logic.rs) and
[game state and MOS services](../src/game.rs). The generator follows direct
branches, calls and fallthrough from &29AB in the relocated address space.
It compiles straight-line blocks into Rust expressions and uses their
original addresses as continuation labels. There is no opcode fetch or
decode at runtime. Reachable instruction bytes are cleared in data.bin.
The startup copy is applied during generation. Stack offsets and flags
are retained for routines that unwind callers or preserve arithmetic flags.
The hand-written Layout implementation is an independent test of the
extraction and drawing rules. The playable application uses the translated
routines.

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

The BASIC presentation is replayed from changed pixel runs and 24 kHz
mono samples captured from jsbeeb. Gameplay uses the extracted MODE 2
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

* The opening replays one post-autoboot recording. Host input latency,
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

The [web replay](../tools/test-web.mjs) checks 24 full RGBA frames and all
576,000 audio samples against a native run over 12 seconds, including the
opening, Escape, menus, player selection, movement and jump input. It also
checks that saved controls are restored. This compares generated output
before the browser scales the picture or resamples the audio for the device.
Real input latency, audio delay and shortcuts reserved by the browser can
vary. The web version pauses on focus loss and discards stalls over 100 ms
to avoid advancing through a long interruption with stale input.
