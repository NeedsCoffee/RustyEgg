# Sound generation and delivery

## Three clocks

| Domain | Unit | Code |
| --- | --- | --- |
| Game | Simulated BBC cycles at 2 MHz and offsets in milliseconds | [Game::admit_sound](../src/game.rs) |
| Sound service | 10 ms, or 5,000 internal ticks | [Output and Synth](../src/audio.rs) |
| Chip and output | 500 kHz internal ticks averaged into device frames | [Chip](../src/chip.rs) |

[Gameplay cues](../src/game/native/sound.rs) describe a channel, envelope,
pitch and duration. The low two channel bits map in reverse order onto
four voices. Bit four flushes pending notes. One duration unit is five
services, with one service subtracted for a flushing note. The game
tracks six logical tone slots on voice zero even without a device.
A full queue yields until its head expires. It must not drop a request
or repeat the gameplay work preceding it.

[Session::step_due](../src/main.rs) adds the step-relative offset to its
simulation time. The mixer queues a note for the **strictly following**
service boundary. A note at 9 ms becomes due at 10 ms, one at 10 ms at
20 ms. Changing this rounding moves chip writes independently of buffer size.

## From commands to samples

1. [LoaderAudio](../src/intro/audio.rs) applies clocked register changes
   to the boot chip state and generates signed 24 kHz samples. Device
   conversion repeats or advances source indices monotonically. Escape
   drops the loader position. Once loading ends, silence continues until
   gameplay is armed and preroll expires.
2. Begin sets preroll to the current buffer length plus one service
   interval. Gameplay uses separate captured divider phases. The synth
   clock begins at tick 1,600. Each service admits queued notes, advances
   attack, decay, sustain or release, then schedules changed registers.
   Per-voice latency accounts for the original service work.
3. Tone pitch indexes a little-endian divider table. The latch carries
   four low bits and a continuation supplies six high bits 25 ticks later.
   Noise uses the low three control bits and resets the feedback register.
   A noise clock selection of three follows the third tone divider.
4. A register write or divider edge invalidates the cached mix. Between
   edges the filter still runs in sample order. Keep the separate rounding
   in the coupling filter and the order of floating-point additions.
   Output carries fractional phase into the next device frame and splits
   each averaging interval at service and register deadlines.

## Backends

Portable desktop and console drain commands through a channel in the CPAL
callback. They convert to the negotiated sample type and duplicate mono
into each channel. The [WASAPI worker](../src/native/sound.rs) owns its COM
interfaces. It waits for a device event, subtracts padding from capacity,
drains commands and fills only the acquired frames. Shutdown signals the
worker and joins it before releasing handles.

[Wasm](../src/web.rs) exposes 480 mono floats per poll. [Web Audio](../web/game.js)
copies each 48 kHz block before scheduling it. The game still generates
samples when output is unavailable. Gain controls mute. A late deadline
or a queue over 100 ms ahead resets scheduling to 30 ms ahead.

If a cue is late, compare game offsets, then service deadlines, then
register writes before looking at device latency. See [testing](TESTING.md)
for exact comparisons and [fidelity](FIDELITY.md) for measured approximations.
