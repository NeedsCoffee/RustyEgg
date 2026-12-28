# Contributing to RustyEgg

## Establish a baseline

Install stable Rust with rustfmt and Clippy, Git and the [platform dependencies](BUILD.md).
Run `cargo run --release --locked` and the [baseline checks](TESTING.md)
before editing. Keep a separate checkout for paired replays. Use isolated
user data for save tests. The offline site also needs the Wasm target,
Python and Node.

## Choose the boundary

* A rule belongs in [native gameplay](../src/game/native.rs). The
  [scheduler](../src/game.rs) owns waits and [Session](../src/main.rs)
  translates elapsed time, keys and sound. Keep windowing, storage and
  device work in platform adapters.
* Follow [the frame order](GAMEPLAY.md) before moving a call. Preserve
  byte wrapping, rejected random draws, empty turns and branch cycles.
  A branch can affect audio even if it draws identical pixels.
* For a new phase identify its entry, return destination and every
  possible yield. Keep production code independent of the test RAM image.
* Preserve file formats and physical key order. Changing a key touches
  saved names, host scan codes, browser indices and touch actions.

Use descriptive names and small routines around actual state changes.
Document units, valid ranges, side effects and failure cases at the
declaration. Explain unusual ordering where it occurs. For unsafe
operations record who owns each pointer or handle, how long it is live
and what bounds the call can access. Keep allocations out of hot loops.
Preserve rounding in [audio](AUDIO.md) and retain a complete image for
[repainting](RENDERING.md).

## Verify and release

Add a failing reproduction for a bug before fixing it. For refactoring,
compare old and new outputs with unchanged fixtures. Run focused tests,
then the [complete validation sequence](TESTING.md). Report the target,
features, first differing step and untested hardware. Keep generated
outputs in `target/`. Leave the original translation and captures intact.

Use focused commits. Release automation lists non-merge subjects in
chronological order. Push the branch and check Desktop builds. Run Pages
on the branch to verify the site without deploying it. Rehearse with a
fresh stable version in the Desktop builds preview field. Inspect all five
archives and the generated notes before merging.

Follow [the publishing procedure](BUILD.md#publishing-a-version). The
tag supplies the version in a disposable checkout. Confirm main CI and
Pages first, tag that exact commit once, then verify the published commit,
release status, downloads and extracted offline HTML.
