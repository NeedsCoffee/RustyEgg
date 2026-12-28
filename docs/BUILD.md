# Building RustyEgg

## From a clean checkout

Install Git and [Rust using rustup](https://rustup.rs/), then follow the
platform section below. Use the current stable toolchain. The project uses
Rust 2024 and recent standard library APIs. The first build downloads the
crates pinned by Cargo.lock. Keep the lockfile and the asset directories.

```sh
git clone https://github.com/NeedsCoffee/RustyEgg.git
cd RustyEgg
rustup toolchain install stable
rustup default stable
rustc --version
cargo --version
```

If using a source ZIP,
extract it and open a terminal in the directory containing Cargo.toml.
Run all commands from that directory. Build output goes into target/
unless CARGO_TARGET_DIR is set. The packaging scripts expect the default.
The normal desktop build needs no original SSD, ROMs, Node.js, Python
or jsbeeb. The minimal build and launch check use Python 3.

## Standalone builds

Rust draws the opening and synthesises its sound. The [build script](../build.rs)
calculates logo vertices and selects the platform backend. The native
engine uses [typed assets](../src/game/assets.rs). The executable
needs no separate files. Only tests read `assets/intro.bin` and `assets/intro.pcm`.

The stable release profile uses size optimisation, link-time optimisation
and stripped symbols. The older `--profile compact` command still works and
uses the same settings in `target/compact/`.

### Minimal desktop and browser releases

For a smaller standalone binary, rebuild the Rust standard library with
the game. This requires nightly Rust and its source component. The commands
below leave the default toolchain and the normal release output unchanged.

```sh
rustup toolchain install nightly --profile minimal --component rust-src
python3 tools/build_minimal.py
```

Use `python` on Windows. The script prints the output directory under
`target/minimal/<target>/release/`. The usual platform dependencies still
apply. For the minimal browser build, run the following instead of the
normal site build, then run the same web parity checks described below.

```sh
rustup target add wasm32-unknown-unknown --toolchain nightly
python3 tools/build-web.py --minimal
```

Both browser builds write `target/site/`. Minimal builds abort immediately
on a panic and omit panic locations and backtraces. Use the stable build
for diagnostics. Release automation sets `RUSTYEGG_NIGHTLY` to
`nightly-2026-12-25` for all release packages. To reproduce
that toolchain locally, install that dated nightly instead of `nightly` in
the commands above and set the same environment variable. On Linux the workflow packages the minimal executable from
`target/minimal/x86_64-unknown-linux-gnu/release/`. On macOS install both
targets with the same nightly and use `bash tools/package-macos.sh --minimal`.
The stable build commands below remain available for debugging.

## Windows x64

Install Visual Studio Build Tools with **Desktop development with C++**,
the MSVC x64 compiler and a Windows SDK. Open a fresh PowerShell window.
If the linker is missing, use Developer PowerShell for Visual Studio.

```powershell
rustup default stable-x86_64-pc-windows-msvc
cargo build --release --locked
.\target\release\rustyegg.exe
```

The standalone GUI executable can be copied out of the build directory.
Windows handles DPI scaling and the app centres itself in the work area.

### Native Windows release

The Windows download uses Win32 for the window, keyboard and save files,
GDI for presentation and event-driven shared-mode WASAPI for audio.
It uses the same Rust session, renderer, mixer, sample conversions and INI
formats as the portable build. Both use the same per-user files.

On Windows, disabling the default `portable` feature selects this backend.
Linux, macOS and WebAssembly retain their existing backends. Run these
checks on a Windows desktop where the test window can be displayed.

```powershell
cargo test --release --locked --no-default-features
cargo run --release --locked --no-default-features
```

For the smallest executable, install the nightly prerequisites above and run

```powershell
python tools/build_minimal.py --native-windows
.\target\minimal-native\x86_64-pc-windows-msvc\release\rustyegg.exe
```

This writes a separate build and has the same diagnostic limitations as
the other minimal builds. Use the normal build for detailed error messages.
The native release uses a Windows audio worker and enters Rust through
the system C runtime when built with panic abort. The default Cargo build
keeps the portable minifb and CPAL backend.

## Linux

Use a desktop session with Wayland or X11 and ALSA audio. On Debian or
Ubuntu install the compiler, linker, pkg-config and development libraries.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libasound2-dev libx11-dev libxkbcommon-dev libwayland-dev
cargo build --release --locked
./target/release/rustyegg
```

On other distributions install equivalent packages. For ALSA detection
errors run `pkg-config --modversion alsa`. A missing display usually means
the process is outside a desktop session. For a headless launch check
install xvfb, xauth and python3 and run `xvfb-run -a python3 tools/smoke.py`.
The desktop compositor controls initial window placement.

To package the native executable with its execute bit preserved, run
`tar -czf target/RustyEgg-linux-x86_64.tar.gz -C target/release rustyegg`
on x86-64. Extract with `tar -xzf RustyEgg-linux-x86_64.tar.gz` and run
`./rustyegg`. Build locally if your system has an older glibc than the
runner. The executable dynamically links the system ALSA library.

### Linux text console (DRM/KMS)

The separate `RustyEgg-<version>-Linux-console-x86_64.tar.gz` release
contains `rustyegg-console`. Extract it and run `./rustyegg-console`.

To play without a desktop, build the console backend in a separate output
directory. On Ubuntu or Debian, install Rust as above and run

```sh
sudo apt-get install build-essential pkg-config libasound2-dev
cargo test --locked --release --no-default-features --features console --target-dir target/console
cargo build --locked --release --no-default-features --features console --target-dir target/console
./target/console/release/rustyegg
```

For the release-sized executable, use the nightly setup above and run
`python3 tools/build_minimal.py --linux-console`. The output is
`target/minimal-console/x86_64-unknown-linux-gnu/release/rustyegg`
on Linux x86-64. The workflow renames it to `rustyegg-console` for packaging.

Launch from a local, active text VT such as `/dev/tty2`. Your session needs
access to the DRM card, control of its display and a working ALSA output.
The game uses the first active KMS output of at least 640×512 with support
for XRGB8888 dumb buffers and page flips. It keeps the display mode and
centres the largest integer multiple of the original image with black borders.
An SSH session or a graphical terminal such as Windows Terminal cannot
provide the VT keyboard or a physical scanout. A VM with an emulated KMS
graphics adapter and keyboard can run it on the guest console.

Press **F12** or **Left Ctrl+C** to quit and restore the text console.
**Escape** retains its in-game behaviour. Key bindings and high scores
share the Linux desktop build's storage directory.

### Optional Linux menu shortcut

From the extracted Linux release, install the game and its launcher for
your account. Your desktop session needs `~/.local/bin` on its PATH.

```sh
install -Dm755 rustyegg ~/.local/bin/rustyegg
install -Dm644 rustyegg.svg ~/.local/share/icons/hicolor/scalable/apps/rustyegg.svg
install -Dm644 rustyegg.desktop ~/.local/share/applications/rustyegg.desktop
```

## macOS

Install Apple’s command line tools with `xcode-select --install`. Wait for
installation to finish. Check that `xcrun --sdk macosx --show-sdk-path`
prints an SDK path. The window backend uses Cocoa and Metal. Audio uses
Core Audio. Run `cargo run --release --locked` for the local architecture.

For a universal app containing Apple Silicon and Intel code, run the
following on a Mac with both Rust targets and the macOS SDK.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
bash tools/package-macos.sh
open target/RustyEgg.app
```

The script targets macOS 11 or later, checks both slices with lipo,
validates Info.plist, applies an ad hoc signature and writes
target/RustyEgg-macOS.zip. It does not notarise the app. If macOS blocks
a downloaded build, build locally from the reviewed source.

## Verification

```sh
cargo test --release --locked
cargo test --release --locked -- --nocapture
rustup component add rustfmt clippy
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
```

The second test command prints timing and audio statistics. The tests use
the recorded data in `tests/fixtures/` and the opening captures in `assets/`.
The Windows tests exercise real windows for default startup placement
and native input and resize. Use an interactive desktop for both. See
[Testing](TESTING.md) for the ignored comparisons and browser replay.
See [BBC fidelity](FIDELITY.md) for the comparisons and their limits.
For manual testing, check the opening, Escape skip, Space, S and player
selection. Resize the window, try movement and jumping, then check that
a completed key remap survives a restart. See [controls](../README.md).

## GitHub Actions

The [desktop workflow](../.github/workflows/desktop.yml) runs on pushes,
pull requests and manual dispatch. Each runner executes the tests and
builds a release. Windows packages the native executable. The browser
release and Pages use the same minimal WebAssembly build. Linux and macOS launch the native executable for 27
seconds to catch startup exits. This does not verify interactive input,
physical sound or the contents of the window. macOS also builds both
architectures and checks the bundle signature. The Linux job also tests
the console backend, compares its replay frames and audio with the desktop
build and checks the error returned without a text VT. Actual scanout and
keyboard input need a local Linux console or a VM with KMS support.

Open **Actions → Desktop builds**, select a run and download the artifact
for your OS. Unzip the outer Actions archive first. Linux contains separate desktop and console tarballs,
macOS contains a zipped app and Windows contains the executable. Artifacts
are temporary workflow outputs and can be rebuilt from the same commit.

## Publishing a version

Push a new stable tag in the form `vMAJOR.MINOR.PATCH` to the GitHub
repository. For example, to release 1.0.1 from the current main branch:

```sh
git switch main
git pull --ff-only
git tag -a v1.0.1 -m "RustyEgg 1.0.1"
git push origin v1.0.1
```

The tag supplies the version in the Actions checkout, including the Cargo
package, lockfile entry, macOS bundle and download names. No version bump
commit is required. Local source builds use Cargo.toml. Use a fresh tag
for each release. Pre-release suffixes and leading zeros are unsupported.

Once all three platform jobs succeed, the release job checks the binaries
and publishes a GitHub release with generated notes and five attachments.
The **What's new** section lists each non-merge commit subject since the
latest published stable GitHub release, oldest first. Write subjects for
readers of the release notes. The previous release must be an ancestor
of the build. The notes also link to the full comparison on GitHub.
Only that job requests write access to repository contents. It uses the
built-in GitHub token. No personal access token is required. Branch pushes,
pull requests and manual runs never publish.

To rehearse, select **Actions → Desktop builds → Run workflow**, choose
main and enter a sample tag such as `v1.2.3` in the optional preview field.
Read the notes in the run summary or download **Release-preview** for
`release-notes.md` and the five downloads under `dist/`.
The Web ZIP contains a single offline copy of `RustyEgg.html`.
The versioned Windows ZIP contains only `RustyEgg.exe` at its root.
The Linux console archive contains only `rustyegg-console`.
The versioned Linux desktop and macOS archives
contain `rustyegg` and `RustyEgg.app` respectively, so shortcuts and
application exclusions can keep using the same names across releases.
No tag or release is created. If a real tagged build fails, inspect the
failed job and use **Re-run failed jobs** for transient errors. An existing
published release is never overwritten.

## Browser and GitHub Pages

Install Python 3 and run these commands at the repository root. The browser
build needs the Rust WebAssembly target and no desktop libraries.
The stable web build uses Cargo's `s` optimisation level. It produced a
smaller module than `z` with the prebuilt standard library. The nightly
`--minimal` build keeps `z`, which was smaller when rebuilding the library.

```sh
rustup target add wasm32-unknown-unknown
python3 tools/build-web.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/site
```

On Windows use `python` in place of `python3`. For offline play, skip the
server command, extract `target/site/RustyEgg-Web.zip` and open
`RustyEgg.html`. It embeds the game, scripts, styles and images.
The offline file requires a browser with `DecompressionStream("gzip")`
to unpack the embedded WebAssembly module. The hosted module stays unchanged.
Local file storage depends on the browser and may change if you move the file.

To preview the hosted version, visit
[localhost:8000](http://localhost:8000/) and click **Play**. Use HTTP so
the browser can fetch the WebAssembly module. Stop the server with Ctrl+C.

To check parity, install the desktop prerequisites above and Node.js 24,
then run the following after building the site. Use the default Cargo target
directory. The first command writes a temporary native replay under `target/`.

```sh
cargo test --release --locked --bin rustyegg web_reference -- --ignored
node tools/test-web.mjs
```

The [Pages workflow](../.github/workflows/pages.yml) runs this check for pull
requests and pushes to `main`. Successful builds on `main` publish the contents
of `target/site` to GitHub Pages. You can also run the workflow manually on
`main`. For a fork, choose **Settings → Pages → Build and deployment → GitHub
Actions** and update the README play link. Desktop releases remain tag-driven.
