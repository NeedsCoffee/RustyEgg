# Testing and investigating differences

Work from the repository root with [the platform prerequisites](BUILD.md).
Use an interactive desktop for Windows window tests. In PowerShell set
`$env:RUSTDOCFLAGS = '-D warnings'` before the documentation command.
In a POSIX shell use `export RUSTDOCFLAGS="-D warnings"`.

```sh
cargo fmt --all -- --check
cargo check --locked
cargo clippy --all-targets --locked
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --doc --locked
cargo build --release --locked
cargo doc --no-deps --document-private-items --locked
```

Run the three ignored checks separately. The browser commands need the
Wasm target, Python and Node. Use `python` on Windows.

```sh
cargo test --release --locked --lib compare_route_engines -- --ignored --nocapture
cargo test --release --locked --bin rustyegg benchmark_session -- --ignored --nocapture
cargo test --release --locked --bin rustyegg web_reference -- --ignored
python3 tools/build-web.py
node tools/test-web.mjs
```

## What each layer proves

| Question | Evidence and limits |
| --- | --- |
| Did the interpreter change? | [Regression tests](../tests/game/regression.rs) check 676 blocks against the original translation for eight flag combinations. The [compiler](../tests/oracle/bytecode.rs) depends on exact input syntax. Do not reformat its source data. |
| Did a native routine change? | [Routine tests](../tests/game/native.rs) drive edge coordinates, all levels, score ties, action boundaries, labels and timing cases. The [comparison harness](../tests/game/comparison.rs) checks phase, registers, flags, cycles, RAM, requests, continuations, notes, queue occupancy and display state. |
| Does the route agree? | The ignored comparison runs independent engines through 11,862 steps and 11,134 input ticks. The regular route test checks recorded changes and 6,107 sound commands. Intermediate service waits explain the different counts. |
| Does production work? | [Production route](../tests/production_route.rs) fingerprints the non-test library and checks a last-life fall through name entry. [Layout tests](../tests/layouts.rs) independently reconstruct all eight layouts. |
| Did rendering change? | [Session tests](../tests/session/mod.rs) cover edges, presentation and loader handoff. [Display tests](../src/display.rs) compare incremental and full decode. Windows also checks GDI band composition. |
| Did sound change? | [Audio tests](../tests/session/audio.rs) separate register timing, waveform, alternate recordings and output rates. Original-machine comparisons include timing and RMS tolerances. Run with `-- --nocapture` for measurements. |
| Does the web build match? | [Node replay](../tools/test-web.mjs) checks hosted and embedded Wasm equality, saved controls, 1,193 opening fields and 572,160 source samples. The 12-second replay compares 24 RGBA frames and all 576,000 mono floats exactly. It does not exercise DOM input, speakers or device resampling. |

## Isolating a regression

1. Keep a separate baseline checkout with the same toolchain, features and
   profile. Preserve both copies of `target/web-reference.bin`. Each poll
   contributes 480 little-endian floats followed every 50th poll, starting
   at zero, by 640 × 512 RGBA pixels. Compare files directly.
2. Narrow down the failing case with a command such as
   `cargo test --release --locked --lib collision_edges_and_wrapped_coordinates_match -- --nocapture`.
   Record the first differing phase and tick. A RAM offset from 0x3000
   through 0x7fff identifies packed screen memory. Compare actor positions
   and pose before investigating [pixel expansion](RENDERING.md).
3. For timing differences inspect branch costs, menu iteration limits,
   service retries and note offsets. Compare chip writes before examining
   the [output filter](AUDIO.md).
4. Recheck the production route and alternate
   [Windows](BUILD.md#windows-x64) and [console](BUILD.md#linux-text-console-drmkms)
   builds. Keep each export before the next overwrites the shared path.
5. Exercise Play, Escape, Space, S, player selection, movement, pause,
   resize, focus loss and restart with isolated user data. Open the offline
   HTML without a server. A 27-second startup smoke test only detects early
   exit. Physical VT input, monitor behaviour and latency need separate checks.

Alternate builds on the same machine. The session benchmark runs five
1,200-poll passes without mixing or presentation. Measure process CPU
separately with the real backend and the same input. Historical comparisons
and approximations are in [FIDELITY.md](FIDELITY.md).
