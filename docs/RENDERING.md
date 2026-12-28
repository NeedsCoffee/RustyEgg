# Rendering

## From the opening to the game

[Intro](../src/intro.rs) looks up the last visible change at or before
the requested 50 Hz field. It can jump over fields without rendering
intermediate images. The final field is 1192. [Teletext](../src/intro/text.rs)
uses glyph smoothing and separated mosaics. The brief reinterpretation
of command bytes during the mode switch is deliberate. [Logo drawing](../src/intro/logo.rs)
uses vertices computed by [build.rs](../build.rs), scanline clipping and
field-specific palette changes. The opening writes directly into the
640 × 512 session image. The game takes over with a fresh packed decoder.

## Address a pixel

[Mode 2](../src/game/mode2.rs) packs a 160 × 256 image into 20,480 bytes.
Game y increases upwards. For a sprite origin convert y to row = 255 − y.
Rows in the host buffer count from the top. For integer x and row, the
byte address relative to the screen is

```text
(row / 8) * 640 + (x / 2) * 8 + row % 8
```

For example, (2, 247) becomes row 8, byte 648, left half. Pixel x=3
shares that byte. Even pixels use bits 7, 5, 3 and 1. Odd pixels use
6, 4, 2 and 0. The next scanline is one byte away within a band and
633 bytes away across its boundary. A normal board tile at (x, y) has
top-left game coordinates (8x, 8y + 7). Keep the byte folding used for
off-board columns in [draw_tile](../src/game/native/drawing.rs).

## Compose and present

[Stage drawing](../src/game/native/stages.rs) paints the HUD and terrain,
then adds the remaining pickups. The board records collision properties
independently of pixels. The VDU decoder collects command arguments and
can replace glyph pixels. Sprite drawing instead walks one-bit rows and
XORs ink only at set bits. Toggle the same position, pose and colour to
erase. This explains why two visually identical yellow inks cannot be
merged. Overlap changes the logical colour before palette lookup.

[Display::update](../src/display.rs) retains the preceding packed bytes.
It skips equal frames, bands, columns and bytes. A lazily built table
expands each byte into two groups of four output pixels. Each row is
repeated twice. Keep the output buffer between updates because untouched
pixels are still part of the frame. Native output is RGB in a word and
Wasm exposes opaque RGBA bytes in memory.

| Presenter | Handling of size and repaint |
| --- | --- |
| [Portable desktop](../src/main.rs) | minifb preserves aspect ratio. Windows can pump events without resubmitting unchanged pixels. |
| [Windows](../src/native/window.rs) | The full image remains available on expose. A 320 × 256 copy is eligible only for clients of 160k × 128k with integer k from 4 through 12. GDI rounds other stretches differently. |
| [Band painting](../src/repaint.rs) | One mask bit represents eight source rows. Combine adjacent bits. At 20 or more bands, a size change or a failed copy, use full submission. |
| [Linux console](../src/console/kms.rs) | Centre at the largest fitting integer scale and honour byte pitch. If a page flip is outstanding, retain dirty state until its completion event. |
| [Browser](../web/game.js) | A separate animation callback checks the dirty flag. Reading pixels acknowledges it. Copy the Wasm view before another call can grow memory. CSS scales the canvas. |

For a seam at a band boundary, compare packed bytes first, then full and
incremental RGB, then the scaled client. [Testing](TESTING.md) separates
these comparisons from the opening-field fixtures.
