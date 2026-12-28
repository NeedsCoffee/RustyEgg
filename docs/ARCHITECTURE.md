# How RustyEgg runs

Start in [Session::poll](../src/main.rs) to follow a key press. Start in
[Game::advance_frame](../src/game.rs) to follow a rule. These are different
clocks. A host poll may advance several steps, and several steps may pass
before the game reaches another input boundary.

```mermaid
flowchart TD
    Host[Window, console or browser] -->|elapsed ms, held keys and edges| Session
    Session -->|field number| Intro[Opening sequence]
    Session -->|held BBC codes and submitted names| Game
    Game -->|current phase| Native[Native rules]
    Native -->|next phase or host request| Game
    Game -->|packed memory| Display[Incremental decoder]
    Intro --> Pixels[Session pixels]
    Display --> Pixels
    Pixels --> Host
    Game -->|timed notes| Session
    Session -->|ordered commands| Mixer
    Mixer --> Device[Audio backend]
    Session -->|completed records| Storage[Files or browser storage]
    Storage -->|staged at boot| Game
```

## Entry points and ownership

[Cargo.toml](../Cargo.toml) selects dependencies and [build.rs](../build.rs)
sets target-specific configuration, generates ring vertices for the opening
and handles Windows resources. The library exposes the game. The binary
owns the session, media and device adapters.

| Configuration | Entry and lifetime |
| --- | --- |
| Portable desktop | [main.rs](../src/main.rs) opens minifb and starts the optional CPAL stream. The loop ends when the window closes or an operation fails. |
| Native Windows | [native::run](../src/native/mod.rs) owns the Win32 window and optional WASAPI worker. The compact aborting build enters through the CRT. Release the session borrow before pumping messages since a resize can synchronously paint. Dropping playback signals and joins the worker. |
| Linux console | [Console](../src/console/mod.rs) checks the active text VT and DRM output before activation. F12, left Ctrl+C or a stop signal ends polling. Field order releases scanout before terminal restoration. |
| Browser | [game.js](../web/game.js) connects [engine.mjs](../web/engine.mjs) to [web.rs](../src/web.rs). The page owns timers and audio. A thread-local Browser retains the session through pause and resume. Blur stops scheduling. Play clears keys before restarting. |

The word native has two meanings here. [game/native.rs](../src/game/native.rs)
implements rules for **every** host. [src/native](../src/native/mod.rs)
implements only the small Windows backend.

## From startup to one step

1. A host creates a desktop game and stages saved records. The session
   starts with the [loader](../src/intro.rs). Escape requests the final
   instruction field and stops loader audio. Even a simultaneous Space
   press needs another poll with Space down to enter the game.
2. Desktop hosts target one poll every 10 ms. They drop missed polling
   deadlines while the session catches up due game steps. The browser
   separately discards stalls over 100 ms. Rendering has its own cadence.
3. The host distinguishes held keys from press edges. The session rebuilds
   the held list in [keymap order](../src/keymap.rs) and uses edges for
   name editing. It echoes up to eight printable bytes in uppercase.
4. Each due step starts with a phase and a cycle count. [Pending](../src/game/phase.rs)
   keeps return destinations for menus, spawning and services. A scan may
   yield between keys. A full tone queue may delay the **same** sound
   request. Consume the destination only when the request succeeds.
5. The session advances its deadline by the returned milliseconds and
   converts sound offsets to simulation time. The first input tick starts
   the gameplay audio timeline. The host drains commands and save requests
   even if the display has no changed pixels.

## Working data and persistence

[GameState](../src/game/state.rs) separates the active turn from four
[player records](../src/game/player.rs). Lives and collected items belong
to the player. Score and bonus are working values copied on turn changes.
The board and packed image are separate. A visible sprite need not be a
solid cell. See [gameplay](GAMEPLAY.md) and [rendering](RENDERING.md).

Boot installs defaults before applying staged bindings and scores at
`FirstEnvelope`. Saving is triggered by the last successful binding or
a committed name. Taking a notification clears it. File I/O stays outside
the engine. [Portable storage](../src/storage.rs) and [Win32 storage](../src/native/files.rs)
write a sibling before replacement. Browser slots 0 and 1 hold keys and
scores respectively. The shared [score codec](../src/scores.rs) requires
ten ordered rows, eight decimal digits and at most eight printable name
bytes. See [user data](../README.md#user-data) for locations.

## Reference boundary

The production engine uses typed state and [cycle costs](../src/game/native/timing.rs).
Test builds can also expose the original memory layout and register flags.
The oracle macro compiles the checked-in translation into a compact
interpreter with direct sprite-loop arms. The game tests can compare this
with both the translation and native routines. Integration tests separately
exercise the production layout. See [testing](TESTING.md) before changing a
phase, and [fidelity](FIDELITY.md) for the original measurements.
