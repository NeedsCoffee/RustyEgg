# RustyEgg

A native Rust port of the BBC Micro Model B version of Chuckie Egg for
Windows, Linux, macOS and the web. All game data is embedded. Playing requires
neither a disk image nor an emulator.

**[Play online](https://needscoffee.github.io/RustyEgg/)** · **[Download the latest release](https://github.com/NeedsCoffee/RustyEgg/releases/latest)** · **[Download for offline browser play](https://needscoffee.github.io/RustyEgg/RustyEgg-Web.zip)**

For offline play, extract the browser ZIP and open `RustyEgg.html` in your browser. No server or installation required.
For Windows, Linux or macOS, choose your platform under **Assets** on the release page.
On Windows, extract the ZIP and run `RustyEgg.exe`.

## Linux console support in 1.2.3

**Linux x86-64** has two downloads. Extract the archive for your session.

| Session | Archive suffix | Run |
| --- | --- | --- |
| X11 or Wayland desktop | `Linux-x86_64.tar.gz` | `./rustyegg` |
| Local text console with DRM/KMS | `Linux-console-x86_64.tar.gz` | `./rustyegg-console` |

The new console build runs fullscreen without a desktop. Launch it from an
active Linux text console such as `/dev/tty2` with access to the DRM card
and ALSA sound. It centres the game at an integer scale on displays of at
least 640×512. Press **F12** or **Left Ctrl+C** to quit. Both Linux builds
share your saved keys and high scores when run under the same account.
For a graphical terminal, use the desktop build.

## About RustyEgg

| Title screen | Level 1 |
| --- | --- |
| [![Chuckie Egg title and high scores](docs/screenshots/title.png)](docs/screenshots/title.png) | [![Hen House Harry jumping between platforms beneath two hens](docs/screenshots/gameplay.png)](docs/screenshots/gameplay.png) |

We disassembled the original 6502 machine code from the
[Chuckie Egg disk image on bbcmicro.co.uk](https://bbcmicro.co.uk/game.php?id=25)
and translated it into Rust. To achieve near-perfect parity with the
original, we carefully compared gameplay, graphics, sound and timing
against the same disk image running in the jsbeeb BBC Micro emulator.

* [Build, test and package the game](docs/BUILD.md)
* [Play on a Linux text console with DRM/KMS](docs/BUILD.md#linux-text-console-drmkms)
* [BBC Model B fidelity, routine map and verification results](docs/FIDELITY.md)
* [Desktop builds and downloadable artifacts](https://github.com/NeedsCoffee/RustyEgg/actions/workflows/desktop.yml)

With Rust and the platform prerequisites installed, run `cargo run --release --locked`.

## Native engine in 1.2.0

All 676 blocks of BBC gameplay now run as native Rust routines. Movement,
collisions, scoring and sound timing still follow the original update order.
The compact interpreter runs alongside the new engine in tests.

The Windows x64 executable is **97 KiB** in our local production build,
down from 373 KiB in 1.1.0. The WebAssembly module shrank from 137 to
79 KiB. These are unpacked sizes. The Windows build uses Win32 for input
and presentation and WASAPI for audio.

In a paired benchmark the first native engine ran the level-nine route
about 12.5 times faster than the compact interpreter. Further changes
cut simulation time by another 15% in a separate comparison. Whole-game
CPU measurements varied too much to establish a change.

The replay matched at all 11,862 steps. The browser comparison also
matched 6,000 pixel buffers and 2,880,000 audio samples. Existing controls
and save files still work. See the [measurements and test coverage](docs/FIDELITY.md#native-gameplay).

## Playing

The opening lasts about 24 seconds. Press Escape to skip it and silence the intro audio. Press Space at the instructions,
S at the high scores, then 1, 2, 3 or 4. Hold S until the prompt appears.
Tap K to change keys. Holding it through the first scan assigns K to Up. For WASD, tap K and enter W, S, A, D, then Space. RustyEgg skips
the BBC keyboard matrix clash check at &09BB. H and duplicate keys remain
unavailable. The original check still runs in emulator comparison tests.

In the browser, select **Play** to enable sound and start the opening.
Switching tabs pauses the game. Select **Resume** to continue. Touchscreens
show extra buttons for starting and playing. Use a keyboard for remapping
and entering high-score names. The browser saves scores and keys locally
for this site, separately from the desktop files. Clearing site data removes them.

On Windows the game opens centred at the monitor's DPI scale without a
console. Drag an edge or maximise the window to enlarge the picture.
The game keeps its 5:4 aspect ratio. Close the window to exit.

| Action | Default key |
|---|---|
| Left / right | comma / full stop |
| Up / down | A / Z |
| Jump | Space |
| Hold | H |
| Abort while holding | Escape |

### Missed jumps with PowerToys Quick Accent on Windows

If you hold a letter key and press **Space** to jump, Quick Accent can
intercept Space and open the accent picker. To prevent missed jumps,
open **PowerToys Settings → Quick Accent** and add `RustyEgg.exe` on its
own line under **Excluded apps**. Since v1.0.2 the executable has kept
the same name, so the exclusion works across updates.

## User data

Both INI files live in the following per-user directories.

| Platform | Directory |
|---|---|
| Windows | `%LOCALAPPDATA%\RustyEgg` |
| macOS | `~/Library/Application Support/RustyEgg` |
| Linux | `$XDG_DATA_HOME/RustyEgg` or `~/.local/share/RustyEgg` |

## Saved controls

Choosing Jump completes the remap and saves all five controls to
`keys.ini`. The next launch restores them.
Closing the game during a remap leaves the previous file intact.
To restore the defaults, close the game and rename or remove keys.ini.
High scores are stored separately.

## High scores

Press Enter after typing your name to save the top ten automatically.
The file is `highscores.ini`. Each ranked
entry contains eight score digits, a comma and up to eight name characters.
The game starts with the original A&F scores if the file is missing or
invalid. Load and save errors appear in the window title. To reset the
table, close the game and rename or remove the INI file.

