# RustyEgg production Rust audit

## Working-tree comparison, 28 December 2026

The baseline includes the uncommitted gameplay and interpreter migration
already present at the start of this pass. Earlier paths and measurements
below describe historical revisions.

| Scope | Before | After |
|---|---:|---:|
| Rust files under `src/` | 48 | 48 |
| Lines under `src/`, including inline tests | 13,082 | 12,393 |
| Rust, web and build or packaging sources | 57 files, 13,681 lines | 57 files, 12,993 lines |
| Portable Windows release | 291,840 B | 290,816 B |
| Native Windows release | 196,608 B | 195,584 B |
| Stable packaged WASM | 100,853 B | 97,912 B |

Physical lines include blanks and comments. The wider count adds `web/`,
`build.rs` and the four build and packaging scripts. Moving audio, intro
and replay tests into `tests/session/` added 483 lines there. The net change
including these tests was 205 fewer lines. No dependency or fixture changed.

### Review decisions

* The sprite constructor derives the timing surcharge from the original
  address, stride and bytes. All 54 records were checked. The gameplay
  dispatcher and comparison hooks still preserve cycle and return ordering.
* The six-tone admission limit allows inline storage. A vacant slot is
  distinct from a zero-duration note. The queue avoids heap growth but was
  several nanoseconds slower per admission in a synthetic stress test.
  The score and name paths retain wrapping and carriage-return termination.
* Session methods now update their own clocks, commands and name buffer.
  Windows records edges for mapped keys while keeping the raw held state.
  Browser saves parse directly from the import buffer. The console scaler
  writes scanlines directly and retains little-endian output and pitch.
* Single-clock loader audio shares the divider-edge calculation with
  gameplay. The multi-clock path retains sample accumulation order.
  Two alternative display loops showed no consistent benefit. Keep the
  verified GDI scales, repaint fallback and audio worker synchronisation.
* Retain target-specific backends, the compact profile alias, resource
  embedding, logo generation, offline packaging and release scripts.
  Stable WASM measured 99,186 B with `z` and 97,912 B with `s`.
  Rebuilding the standard library gave 81,298 B with `z` and 84,583 B
  with `s`, so only the stable packaging command changed.

### Verification and limits

Windows passed 47 default tests in both optimised test and release profiles,
46 native release tests and all three ignored checks. The interpreter matched
11,862 steps over 11,134 ticks. The native replay matched all 33,761,280
baseline bytes. An additional paired WASM run compared every 640 by 512
frame at 1,200 polls and 576,000 float samples against the baseline.
Hosted and offline Chromium smoke checks covered play, Escape, Space and
sound toggling. The web suite matched 1,193 opening fields and 572,160
source samples. The WSL desktop and console release suites passed 43 and
45 tests. Strict default Clippy passed for both Windows and Linux backends
and WASM. macOS checks lacked Cocoa headers. No physical DRM scanout or
macOS runtime was tested.

In 12 interleaved Node replay runs per build, median time fell from 38.53
to 33.55 ms. WASM linear memory stayed at 2,555,904 B. Two 15-second
native Windows opening runs per build with a real window and the Windows
audio client loaded averaged 375 versus 367 ms of process CPU time,
3.97 versus 3.98 MiB private memory and 17.38 versus 17.75 MiB peak
working set. Variation exceeded the differences. This does not establish
a whole-application speedup or memory saving. These checks cover the
recorded workloads and do not prove equivalence for all inputs.

## Implementation status

**Clippy follow-up** — Both macOS targets now pass with zero warnings under default, pedantic and nursery checks with warnings denied. The [verification record](#clippy-verification) supersedes the earlier lint counts for the updated source. Earlier entries remain historical evidence.

**84 recommendations implemented, one retained after review.** All 85 IDs are accounted for in the [implementation log](#implementation-log). X03 explicitly requires preserving the lock if equivalent scheduling cannot be established. The remaining audit text describes the pre-refactoring source and its original line numbers.

The implementation started from `c9f9d874bc6e51139bebdc6587d9915bd92da90f`. Its Rust code matches the audited revision. The new `src/game/comparison.rs` and `src/game/native/trace_sites.rs` are test-only. Timed board operations now live in `src/game/native/terrain.rs`.

The [verification results](#verification-results) include a byte-for-byte comparison of both revisions over 11,862 steps. No differences were found on that route.

## Executive summary of the original audit

Reviewed commit `e1a2d31b59742f5ef0e253b87ba61638f61bf16d`. The production game runs native Rust rules. The register file, processor flags, emulated stack, address dispatcher and 64 KiB comparison image belong to the reference configuration. The most consequential assembly inheritance is **how work is split and resumed**. A phase, a request, its return destination and a cycle charge can be changed separately. The host then infers whether to wait, retry, present or play audio. Start with **G03, G05–G07 and P03**.

The review identifies **85 changes** and **33 justified exceptions**. Each row covers one decision, grouping sites that must change together. Priorities indicate leverage or importance of protection. Risk estimates the chance of changing behaviour if the site is edited. No row authorizes a change to the original quirks.

| Decision | Count | Meaning |
|---|---:|---|
| Remove | 9 | Drop redundant representation or work while keeping any visible cost or effect. |
| Refactor | 48 | Express the same rule more directly in Rust. |
| Encapsulate | 28 | Keep the specialised behaviour behind a narrower interface. |
| Retain | 33 | Preserve the stated implementation property for the reason given. |

P1 covers foundational contracts and high-impact boundaries. P2 covers focused changes with substantial maintenance value. P3 covers local simplifications or conditional opportunities. H means timing, state, pixels, samples or lifetime can change across a boundary. M means a local behavioural contract needs comparison. L means equivalence is bounded and straightforward to check. These are maintenance findings, not a count of confirmed runtime defects.

## Scope and evidence

- Reconciled the filesystem and tracked Rust inventory with Cargo roots, build-script cfg selection, module declarations, macros and includes. Of 59 Rust files, 53 contain production code. Excluded `src/logic.rs` via `src/game.rs:206–210`, `src/game/phase_trace.rs` via `src/game/phase.rs:159–160`, `src/game/native/tests.rs` via `src/game/native.rs:197–198`, plus `tests/layouts.rs`, `tests/production_route.rs` and `tests/oracle/bytecode.rs`. Inline tests, test-only branches and fixture bodies were excluded. Test consumers were consulted for compatibility.
- Parsed the 53 files with Tree-sitter Rust 0.24.2, with no syntax errors. Walked nested items, filtering test attributes and retaining the union of platform branches. Counted **436 function definitions**, 49 structs, 19 enums, four aliases, 63 constants, three statics and three macro definitions before expansion. The checklist adds generated keyboard items, browser imports and the thread-local explicitly. Counts include distinct entry-point definitions. Closures, variants, local declarations and asset data were reviewed with their owners.
- Three independent parallel manual passes covered the game host and model, the shared native gameplay routines, and the build and platform adapters. The fourth manual pass covered the library root, audio, chip, loader, intro and display. Each pass included unflagged bodies. The separate repository-wide pass traced shared representations and callers. The final challenge pass revisited blocked operations, arithmetic edge cases, aliasing, test-only paths and lint suggestions.
- Searched for register and stack operations, cfg and trace sites, addresses, wrapping and saturating arithmetic, casts, sentinels, masks, array indexing, phase returns, queue operations, clock factors, unsafe blocks, ownership, unchecked assumptions and repeated geometry. Search hits inside test macros were checked against expansion semantics. For example, the address passed to traced! and the register expressions in snapshot! do not execute in production.
- Ran `cargo clippy --locked` with `-W clippy::pedantic -W clippy::nursery` and separate temporary target directories. No fix mode. Counts below are Cargo's per-unit warning totals, overlapping heavily across builds. Windows Clippy was 0.1.100. Linux checks ran inside Ubuntu WSL with a temporary stable toolchain copy.

| Successful configuration | Build script | Library | Binary |
|---|---:|---:|---:|
| Windows default portable | 8 | 147 | 110 |
| Windows release, --no-default-features | 8 | 147 | 148 |
| wasm32-unknown-unknown, --no-default-features | 8 | 147 | 93 |
| Linux default portable | 9 | 147 | 90 |
| Linux --no-default-features --features console | 9 | 147 | 103 |

The lint review grouped repeated diagnostics by their underlying cause. Examples include N10–N12 for long staging routines, N16 for signed conversions, N22 for bonus logic, P18 for exported ABI and X01 for bit width. Cosmetic import expansion, semicolons, universal const or must-use annotations and interchangeable if-let spellings do not independently justify changes. Avoid automatic arithmetic fixes, especially fused floating-point evaluation.

### macOS verification

[GitHub Actions run 52133049833](https://github.com/NeedsCoffee/RustyEgg/actions/runs/52133049833) checked out the audited commit directly on an arm64 macOS 15.8.3 runner with SDK 15.5 and Clippy 0.1.101. The full desktop command was `cargo +stable clippy --locked --target <target> --message-format short -- -W clippy::pedantic -W clippy::nursery`. Both invocations completed successfully with warnings. The Intel target was cross-checked on Apple Silicon. Neither binary was executed by this lint job.

| Target | Build script | Library | Desktop binary | Total warnings |
|---|---:|---:|---:|---:|
| `x86_64-apple-darwin` | 9 | 147 | 90 | 246 |
| `aarch64-apple-darwin` | 9 | 147 | 90 | 246 |

All 246 diagnostic locations and messages matched between targets. After normalising path separators, the only diagnostic absent from the Windows default run was the early return in `build.rs:39` (RP01). No additional action items arose. These full checks supersede the isolated library checks on Windows, where the desktop dependencies lacked Cocoa and AudioUnit headers.

## Production checklist

Each checked row records manual review. Line counts cover the whole source file to make the snapshot reproducible. Numbers in the last column locate declaration starts. Repeated method names belong to their enclosing types. Items without an action row passed review as written, subject to the exceptions and shared contracts below.

| Reviewed source | Lines | Declaration index |
|---|---:|---|
| [x] `build.rs` | 49 | 5 logo_vertices(), 25 main() |
| [x] `src/audio.rs` | 612 | 9 Stage, 17 Envelope, 24 load(), 50 advance(), 66 Voice, 75 enqueue(), 83 service(), 112 Synth, 122 new(), 133 enqueue(), 136 service(), 185 apply_events(), 196 Command, 204 SERVICE, 205 service_time(), 209 Output, 217 new(), 226 schedule(), 231 process_events(), 244 sample(), 263 Mixer, 272 new(), 281 command(), 291 sample(), 306 Playback, 309 start(), 358 render_samples() |
| [x] `src/chip.rs` | 150 | 2 Chip, 16 new(), 37 write(), 56 advance_dividers(), 97 accumulate(), 115 sample(), 120 filter(), 126 loader_start(), 136 gameplay_start() |
| [x] `src/console/kms.rs` | 232 | 11 Card, 13 as_fd(), 20 Frame, 26 new(), 34 Display, 46 open(), 68 open_card(), 121 activate(), 133 present(), 167 drop(), 184 scale() |
| [x] `src/console/mod.rs` | 48 | 8 Console, 15 open(), 23 is_open(), 27 read_keys(), 31 is_key_down(), 35 is_key_pressed(), 39 present(), 43 set_title() |
| [x] `src/console/terminal.rs` | 203 | 6 KDSETMODE, 7 KDGETMODE, 8 KDGKBMODE, 9 KDSKBMODE, 10 VT_GETSTATE, 11 KD_GRAPHICS, 12 K_MEDIUMRAW, 13 F12, 14 STOP, 16 stop(), 20 checked(), 28 code(), 39 Keys, 46 new(), 54 feed(), 71 Terminal, 79 open(), 109 activate(), 135 read_keys(), 151 down(), 154 pressed(), 157 quit(), 165 drop() |
| [x] `src/display.rs` | 180 | 2 color(), 11 decode(), 17 Display, 26 desktop(), 34 compact_frame(), 50 dirty_bands(), 54 update() |
| [x] `src/game/actors.rs` | 141 | 5 DuckPose, 14 faces_right(), 18 flap(), 27 sprite(), 28 FIRST_DUCK, 35 Duck, 51 spawn(), 60 set_released(), 71 released(), 82 pose(), 94 advance(), 111 Lift, 121 reset(), 126 moving_slot(), 137 advance() |
| [x] `src/game/assets.rs` | 1165 | 2 Layout, 33 LAYOUTS, 516 Sprite, 523 SPRITES, 1038 Caption, 1073 content(), 1147 PALETTE, 1148 DEATH_NOTES |
| [x] `src/game/board.rs` | 125 | 6 Board, 13 TILE_SIZE, 14 WIDTH, 15 HEIGHT, 17 clear(), 21 offset(), 25 tile(), 37 set(), 45 Pickup, 51 sprite(), 57 colour(), 67 Tile, 76 with_ladder(), 84 platform(), 88 ladder(), 92 terrain_sprite() |
| [x] `src/game/hen.rs` | 159 | 5 Direction, 15 from_bit(), 25 horizontal(), 29 opposite(), 41 Hen, 53 HenPhase, 63 next(), 89 HenPose, 118 sprite(), 119 FIRST_HEN, 123 extends_left(), 129 step(), 147 peck() |
| [x] `src/game/input.rs` | 99 | 5 FixedKey, 22 Bindings, 25 DEFAULT_KEYS, 28 storage_code(), 32 keys(), 36 key(), 40 assign(), 46 from(), 51 MatrixKey, 57 from(), 67 Controls, 70 RIGHT, 71 LEFT, 72 DOWN, 73 UP, 74 JUMP, 75 QUIT, 77 press(), 80 idle(), 83 quit(), 86 jump(), 89 directions(), 92 movement() |
| [x] `src/game/mode2.rs` | 65 | 2 WIDTH, 3 HEIGHT, 4 BAND_HEIGHT, 5 BAND_BYTES, 6 SCREEN_BYTES, 8 column_offset(), 12 offset(), 16 next_row(), 26 clear_window(), 38 packed_ink(), 44 draw_character() |
| [x] `src/game/native/actors.rs` | 638 | 17 check_platform(), 122 erase_pickup(), 142 draw_player(), 153 draw_bird(), 165 draw_character(), 174 draw_hen(), 194 animate_lift(), 226 read_tile(), 238 store_tile(), 243 tile_index(), 268 update_birds(), 303 move_duck(), 352 probe(), 358 Directions, 361 insert(), 364 remove(), 367 sample(), 372 unique_direction(), 383 select_direction(), 427 choose_direction(), 509 move_hen(), 579 collision_delta(), 583 collisions() |
| [x] `src/game/native/bonus.rs` | 52 | 11 check_bonus(), 21 award_bonus() |
| [x] `src/game/native/controls.rs` | 310 | 11 display_bindings(), 33 list_bindings(), 38 begin_binding(), 58 begin_key_selection(), 62 scan_modifier(), 81 check_modifier(), 98 scan_keyboard(), 104 check_keyboard(), 111 reject_binding(), 121 poll_resume(), 125 check_pause_key(), 147 poll_while_paused(), 155 check_unpause(), 165 read_controls(), 171 apply_binding(), 204 poll_control(), 221 start_binding(), 229 RESERVED_H, 232 validate_binding() |
| [x] `src/game/native/countdown.rs` | 145 | 5 Counter, 11 digits(), 18 column(), 26 DigitChange, 33 decrement(), 45 countdown(), 86 advance_clock(), 128 decrement_bonus() |
| [x] `src/game/native/drawing.rs` | 245 | 9 key_label(), 114 bound_key(), 123 KEY_PROMPTS, 131 show_bindings(), 159 next_row(), 177 draw_tile(), 199 draw_caption(), 206 print_string(), 238 show_player_number() |
| [x] `src/game/native/frame.rs` | 85 | 7 read_clock(), 25 poll_pause(), 32 move_player(), 39 play_footstep(), 46 update_actors(), 57 check_death(), 71 check_level() |
| [x] `src/game/native/menu.rs` | 345 | 15 boot(), 23 initialise(), 41 configure_envelopes(), 59 set_palette(), 78 choose_players(), 92 start_timeout(), 103 poll_players(), 107 check_player_count(), 154 start_players(), 159 attract(), 172 display_high_scores(), 184 show_instructions(), 207 begin_demo(), 222 wait_for_start(), 264 demo(), 276 check_start(), 287 check_redefine(), 302 restart_title(), 307 menu_input(), 314 start_delay(), 320 wait_for_menu_input(), 328 advance_delay() |
| [x] `src/game/native/movement.rs` | 594 | 14 move_player(), 40 TILE_SIZE, 42 TilePosition, 48 shifted_tile(), 50 HALF_RANGE, 51 AFTER_WRAP, 66 face_travel(), 79 player_tile(), 89 walk(), 158 stop_at_wall(), 166 climb(), 226 grab_ladder(), 301 land(), 351 over_lift(), 362 board_lift(), 404 jump(), 440 fall(), 455 ride(), 478 advance_player(), 482 advance_axis(), 522 check_pickup(), 571 collect() |
| [x] `src/game/native/players.rs` | 77 | 5 init_player(), 17 load_player(), 29 save_player(), 42 reset_state(), 57 random_byte() |
| [x] `src/game/native/requests.rs` | 40 | 8 await_host(), 17 poll_key(), 22 sound(), 36 wait() |
| [x] `src/game/native/round.rs` | 230 | 17 announce_player(), 39 ready(), 43 start_level(), 54 clear_escape(), 68 next_level(), 77 begin_death(), 86 lose_life(), 114 enter_score(), 121 show_ranking(), 125 retire_player(), 136 next_player(), 153 place_player(), 168 spawn() |
| [x] `src/game/native/scores.rs` | 330 | 16 add_score(), 42 score_digit(), 66 draw_digit(), 83 seed_scores(), 101 find_score(), 142 insert_score(), 163 show_scores(), 259 rank_score(), 293 flush_keys(), 298 disable_escape(), 303 request_name(), 309 copy_name() |
| [x] `src/game/native/sound.rs` | 110 | 8 play_death_note(), 48 movement_sound() |
| [x] `src/game/native/sprite.rs` | 66 | 7 xor_sprite() |
| [x] `src/game/native/stages.rs` | 526 | 15 draw_level(), 196 stamp(), 204 hud_digit(), 208 draw_hud(), 356 player_panel(), 414 initialise_players(), 435 title_screen(), 442 draw_title(), 466 instructions(), 475 title_sprite(), 488 award_life(), 502 draw_life() |
| [x] `src/game/native/timing.rs` | 135 | 5 player_input(), 16 player_pose(), 31 duck_pursuit(), 35 lift_step(), 39 PAGE_SIZE, 41 page_crossing(), 45 sprite_pixel(), 49 tile_index(), 53 tile_access(), 59 direction_scan(), 64 hen_step(), 74 hen_peck(), 80 score_comparison(), 92 score_digit(), 96 direction_probe(), 105 countdown_digit(), 109 PLAYER_SELECTION_POLLS, 111 player_poll(), 117 DELAY_STEPS, 118 GROUP, 119 STEP_COST, 120 GROUP_COST, 122 delay_cost(), 126 menu_delay() |
| [x] `src/game/native.rs` | 198 | 17 snapshot, 26 traced, 36 probe_height(), 67 PixelPosition, 71 pixel_position(), 91 select_sprite(), 109 run() |
| [x] `src/game/phase.rs` | 241 | 2 Phase, 163 DemoScreen, 170 resume(), 181 Pending |
| [x] `src/game/player.rs` | 87 | 5 PlayerRecord, 27 reset_pickups(), 30 collected(), 41 collect(), 56 PlayerPose, 69 at(), 83 sprite(), 84 FIRST_PLAYER |
| [x] `src/game/ranking.rs` | 62 | 5 Score, 9 Award, 14 DigitChange, 22 earns_life(), 29 award(), 59 Ranking |
| [x] `src/game/rng.rs` | 40 | 4 GameRng, 7 reset(), 10 set(), 20 seed(), 30 byte(), 33 advance() |
| [x] `src/game/schedule.rs` | 46 | 5 Schedule, 12 Update, 19 new(), 27 advance(), 43 footstep_due() |
| [x] `src/game/state.rs` | 496 | 18 Action, 28 Facing, 36 GameState, 210 player_sprite(), 221 set_pose(), 232 PLAYER_SLOTS, 234 bonus_finished(), 245 action(), 260 set_action(), 272 hen(), 294 set_hen(), 311 has_lift(), 322 request_life(), 333 take_extra_life(), 345 reset_players(), 358 lives(), 369 active_lives_mut(), 380 load_turn(), 398 save_turn(), 413 active_record(), 417 active_record_mut(), 421 record_death(), 432 revive(), 436 is_dead(), 447 facing(), 462 face(), 473 pickup_position(), 484 SpriteColour, 487 YELLOW, 488 MAGENTA, 489 GREEN, 490 ALT_YELLOW, 491 CYAN, 493 mask() |
| [x] `src/game.rs` | 1821 | 29 HighScores, 33 Game, 116 SoundEvent, 122 Note, 130 CHANNEL_MASK, 131 FLUSH_QUEUE, 132 QUEUED_TONE, 133 IMMEDIATE_TONE, 134 IMMEDIATE_NOISE, 136 voice(), 139 flushes_queue(), 143 command(), 168 Request, 259 desktop(), 265 set_player_lives(), 269 set_player_score(), 274 kill_player(), 278 rankings(), 282 screen(), 285 key_character(), 292 binding(), 295 boot(), 381 restore_keys_on_boot(), 384 take_completed_keys(), 387 restore_scores_on_boot(), 390 take_completed_scores(), 393 entering_name(), 396 echo_name(), 440 transition(), 455 after_request(), 468 exit_attract_mode(), 521 write(), 571 emit(), 582 output_byte(), 592 run_phase(), 600 step(), 706 key_down(), 710 step_inner(), 816 advance_frame(), 817 FRAME_CYCLES, 818 MAX_STEP_CYCLES |
| [x] `src/intro.rs` | 135 | 4 FIELDS, 13 Intro, 17 new(), 20 skip(), 23 pending(), 28 display() |
| [x] `src/keymap.rs` | 174 | 11 keyboard, 15 Key, 17 SCANS, 18 NAMES, 19 KEYS, 90 named_keys(), 97 ACTIONS, 99 parse(), 121 load(), 130 encode(), 145 save() |
| [x] `src/lib.rs` | 1 | 1 game module export |
| [x] `src/loader_audio.rs` | 102 | 5 commands(), 53 LoaderAudio, 62 new(), 73 sample_at(), 80 next() |
| [x] `src/loader_logo.rs` | 258 | 3 Point, 4 Canvas, 8 span(), 11 triangle(), 14 clipped_triangle(), 44 text(), 59 logo(), 99 banner(), 142 rays(), 186 draw() |
| [x] `src/loader_text.rs` | 273 | 4 glyph(), 44 cell(), 60 BOOT, 71 boot(), 107 INSTRUCTIONS, 121 instructions(), 209 switch() |
| [x] `src/main.rs` | 464 | 38 Session, 51 new(), 64 poll(), 144 wait_for_poll(), 145 PERIOD, 159 main(), 167 main(), 172 main(), 185 run(), 194 open_window(), 214 run_session() |
| [x] `src/native/files.rs` | 207 | 11 Directory, 13 BACKSLASH, 14 SLASH, 16 variable(), 36 user(), 45 path(), 53 load(), 95 save() |
| [x] `src/native/mod.rs` | 74 | 9 run() |
| [x] `src/native/sound.rs` | 261 | 16 Shared, 21 Playback, 26 event(), 38 start(), 68 submit(), 75 drop(), 83 audio_worker(), 98 Render, 99 render(), 121 format(), 156 play() |
| [x] `src/native/window.rs` | 283 | 15 State, 21 Window, 30 open(), 80 session(), 83 opened(), 86 title(), 91 down(), 94 pressed(), 97 present(), 129 drop(), 139 client(), 147 procedure(), 181 draw(), 194 RgbBitmap |
| [x] `src/placement.rs` | 124 | 7 enable_dpi_awareness(), 14 bounds(), 32 center(), 38 center_handle() |
| [x] `src/repaint.rs` | 108 | 5 bands(), 25 paint(), 39 BAND |
| [x] `src/scores.rs` | 119 | 8 parse(), 38 load(), 49 encode(), 66 save() |
| [x] `src/storage.rs` | 54 | 3 data_root(), 12 directory(), 48 save() |
| [x] `src/web.rs` | 137 | 8 register_key, 9 load, 10 save, 13 read(), 19 write(), 25 KEYS, 26 FRAMES, 27 Browser, 36 APP, 40 new(), 60 init(), 67 key(), 75 clear_keys(), 83 poll(), 106 action(), 117 pixels(), 125 frame_changed(), 130 samples() |

## Recommended changes

### Game host and state

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| G01 | `src/game.rs:33–96,295–379` Game, Game::boot · `src/game/state.rs:34–193` GameState | Refactor | P2 | H | One aggregate owns menu polling, in-flight host work, shortcut history, audiovisual clocks and persistence alongside a second flat state. Group only fields that change together, starting with shortcuts and audio pacing below. Keep the heap allocation and initial drift 8, the two residual hen positions, binding sentinel and 30 ms initial step. Do not default the whole game. |
| G02 | `src/game.rs:47–63,329–345,440–466,571–605,710–716,816–817,960–965` Game::boot, transition, after_request, emit, run_phase, step, step_inner, advance_frame | Refactor | P2 | H | Test scaffolding determines signatures and threads a reference selector through live scheduling. Concentrate oracle state and the reference switch in a test adapter. Have the production entry invoke native dispatch directly and keep differences in phase execution, host return and menu delay at the adapter boundary. Preserve independent dispatch, byte/register comparisons and each trace point. The current build carries no live CPU registers. |
| G03 | `src/game.rs:167–180,455–466,964–1121` Request, Game::after_request, advance_frame · `src/game/phase.rs:181–188` Pending · `src/game/native/requests.rs:8-40` await_host, poll_key, sound, wait, `src/game/native/controls.rs:11-31,62-79,98-102,204-216,280-283` display_bindings, scan_modifier, scan_keyboard, poll_control, validate_binding, `src/game/native/movement.rs:555-568` check_pickup, `src/game/native/scores.rs:303-307` request_name | Encapsulate | P1 | H | The phase, payload and destination are written separately. A mismatch reaches an unreachable arm or missing continuation. Issue work via one constructor accepting operation and successor, derive the phase from the operation, and distinguish explicit no-op keyboard and system barriers from idle. Consume the pending pair only after completion. A blocked name or full tone queue must retry the same operation. Preserve pickup-specific costs and the different charges for fixed and bound keys. |
| G04 | `src/game/phase.rs:162–189` DemoScreen::resume, Pending · `src/game.rs:468–477` Game::exit_attract_mode · `src/game/native/round.rs:43-52,153-166` start_level, place_player, `src/game/native/menu.rs:222-274,320-345` wait_for_start, demo, wait_for_menu_input, advance_delay | Refactor | P2 | H | Menu and spawn slots accept any phase despite four and two legal returns. Mirror DemoScreen with constrained destinations for score/key waits and game/demo spawn. Keep cancellation of only the menu slot and allow nested host waits. Coordinate with G03. Keep demo interruption distinct from cancellation. |
| G05 | `src/game.rs:816–835,941–959,979–1017,1129–1169` Game::advance_frame | Encapsulate | P1 | H | IRQ phase, presentation cost, frame budgets and bonus carry share inline numeric formulas. Extract clock operations for read, spawn reset, delay, bonus and ordinary yield with named cycle and millisecond constants. Preserve the previous IRQ remainder, first 10 ms, 108/200000 scaling, exact intermediate integer roundings, 10744/11004 factors and denominator 20000000. Keep separate floor, nearest and ceiling conversions. |
| G06 | `src/game.rs:834–835,860–867,964–973,1129–1169` Game::advance_frame | Refactor | P1 | H | Frame-entry flags and before/after phase tests determine exits in different places. Represent a frame context and return an explicit continue or yield decision after each completed phase. Preserve the initial playing snapshot before shortcuts, bonus snapshot after them, keyboard-only pause check, playing menu budget +1, strict versus inclusive limits and 24 prompt waits. Keep early blocked-service exits distinct. Do G05 first. |
| G07 | `src/game.rs:43–45,80,819–829,1069–1103` Game::advance_frame | Encapsulate | P1 | H | Sound backpressure and event placement are coupled to host dispatch. Give the simulation its own queue operation for elapsed time and admission returning either a wait or an event. Preserve processing before prompt waits, voice zero only, movement flag update before blocking, flush before capacity six, 50 ms units, 10 ms subtraction, 3 ms first offset and 645 cycles on success. Never derive game pacing from the mixer. Coordinate G03/G05. |
| G08 | `src/game.rs:115–154` Note, Note::voice, flushes_queue, command | Encapsulate | P2 | M | Raw channel combines queue policy and voice and callers construct packed values. Add constructors for queued tone, immediate tone and immediate noise. Keep the packed command serializer and reverse voice mapping at the sound boundary. Preserve existing public construction where required by consumers. |
| G09 | `src/game.rs:82–85,282–284,396–402,521–564,582–591` Game::screen, echo_name, write, output_byte · `src/game/mode2.rs:2–6,26–36` clear_window | Encapsulate | P1 | H | The host parses numeric VDU opcodes, lengths and coordinates in two matches and stores four unlabelled bounds. Move decoder state and named bounds into the engine’s Mode 2 module, reuse SCREEN_BYTES and screen dimensions, and expose an operation accepting a byte. Preserve partial commands including ignored payloads, charging only the first byte after play begins, echo without cost, cursor restore, inverted Y and inclusive clear. A fixed ten-byte buffer suffices for these commands. |
| G10 | `src/game/assets.rs:1037–1108` Caption::content · `src/game/state.rs:177–186` GameState · `src/game/native/drawing.rs:206-236` print_string, `src/game/native/menu.rs:59-68` set_palette, `src/game/native/scores.rs:174-182,243-246,268-287` show_scores, rank_score | Refactor | P1 | M | Three dynamic captions use mutable two-byte fields and patch hard-coded offsets in every copied template. Pass row Y or palette entry as typed parameters and emit static and dynamic slices directly. Keep encoded bytes, read surcharge, byte count and order identical. Keep legacy scratch writes in the trace adapter. Follow G09. Remove the 64-byte template copy and preserve little-endian coordinates. |
| G11 | `src/game.rs:68,86,396–402,1104–1115` Game::echo_name, advance_frame · `src/game/state.rs:183` GameState::entered_name · `src/game/native/scores.rs:309–330` copy_name | Remove | P2 | M | Host input travels from String through a nine-byte CR-terminated scratch area, then gets scanned again. Share an eight-byte limit and keep the accepted prefix with its byte length and qualified row in production. Preserve first CR, truncation by bytes, blank padding, delayed commit and the full-length timing branch. Keep original terminator writes for comparison. |
| G12 | `src/game.rs:34–37,836–859,865–867,975` Game::advance_frame | Refactor | P2 | M | Two held bits and a parallel player array are manipulated by scheduler branches. Extract shortcut edge detection and per-slot eligibility with GameState::PLAYER_SLOTS as the capacity. Sample both edges even outside play, preserve skip priority and life cap, and clear eligibility only on ChoosePlayers. Do not replace the test assignment of one with an increment. |
| G13 | `src/game.rs:87–90,381–392,868–886` Game::restore_keys_on_boot, restore_scores_on_boot, take_completed_keys, take_completed_scores, advance_frame | Refactor | P2 | M | FirstEnvelope implicitly marks the only safe restore point and a separate phase marks score persistence. Name the post-default restore boundary, consume both options there and publish the score notification on entering CommitScore. Keep the timing of CommitScore if a step yields between copy and commit. Keys still notify only after the last assignment. |
| G14 | `src/game.rs:285–291,314` Game::key_character, boot · `src/game/state.rs:190` GameState::keyboard | Remove | P3 | L | Every game copies the immutable 128-byte character table into mutable state. Use a shared include_bytes constant for production lookup, retain the zero fallback and populate the oracle RAM view in tests. |
| G15 | `src/game/input.rs:19–49,65–98` Bindings::key, assign, Controls::press, directions, movement · `src/game/native/controls.rs:38-60,165-198,204-227,232-310` begin_binding, begin_key_selection, read_controls, apply_binding, poll_control, start_binding, validate_binding, `src/game/native/drawing.rs:123-158` KEY_PROMPTS, show_bindings | Refactor | P1 | M | Prompt order, persisted key order and bit position differ but all take integers. Use one control-slot enum with a fixed poll order and separate prompt order. Translate to array indices and masks only in Bindings and Controls. Pass a pressed-direction count to timing, preserving simultaneous opposite keys even when displacement cancels. Retain the public index adapter. Derive poll length from the controls, independent of KEY_PROMPTS. Keep reverse duplicate checks, reserved H last and separate cursors. |
| G16 | `src/game.rs:66–67,79,706–708,1024–1059` Game::key_down, advance_frame | Encapsulate | P2 | M | Keyboard scan results occupy separate boolean and optional slots and fixed and dynamic checks duplicate lookup. Isolate ordered key queries and typed scan outcomes behind the host operation in G03. Preserve first-element filtering of 255 without skipping to the next key, modifier priority, and the extra 224 cycles for ordinary keys only. |
| G17 | `src/game/state.rs:43–85,210–269,447–478` GameState::player_sprite, set_pose, action, set_action, facing, face, pickup_position · `src/game/native/round.rs:153-166,198-221` place_player, spawn, `src/game/native/movement.rs:478-502` advance_player and nested advance_axis | Refactor | P2 | H | Position, tile, sub-tile, velocity, action, age and drift can be independently overwritten anywhere. Group player motion and expose the actual update operations. Preserve distinct pixel and tile values, midpoint pickup rounding, drift history and byte wrap. Do not derive one representation by division. Use the existing accessors as the oracle interface. Group each axis and return crossing costs explicitly from its update. Retain the separate hen spawn conversion including the 20-pixel offset. |
| G18 | `src/game/state.rs:107–110,232,345–419` GameState::reset_players, lives, active_lives_mut, load_turn, save_turn, active_record, active_record_mut · `src/game/player.rs:5–24` PlayerRecord | Refactor | P2 | M | A byte player ID repeatedly becomes a slice index and save and load duplicate a list of turn fields. Centralize checked slot conversion and group score, bonus and completion into a turn value transferred at the existing boundaries. Keep live and saved values distinct, reset only levels and lives here, and preserve four-slot rotation including inactive slots. |
| G19 | `src/game/actors.rs:27–30` DuckPose::sprite · `src/game/hen.rs:118–121` HenPose::sprite · `src/game/player.rs:83–86` PlayerPose::sprite · `src/game/board.rs:51–56,92–99` Pickup::sprite, Tile::terrain_sprite · `src/game/native.rs:91-106` select_sprite, `src/game/native/stages.rs:95-98,169-176,208-264,297-328,393-408,442-465,502-526` draw_level, draw_hud, player_panel, draw_title, draw_life, `src/game/native/scores.rs:66-78` draw_digit, `src/game/native/actors.rs:165-191,194-224` draw_character, draw_hen, animate_lift, `src/game/native/round.rs:168-182` spawn | Encapsulate | P1 | M | One-based asset numbers and enum declaration order implicitly determine images. Give the asset layer a sprite ID with named ranges and explicit pose mapping, converting to a table index once. Verify every mapping, including terrain combination 3 sharing the egg slot and the digit base. Preserve timing charged at selection. Include the lift, cage, HUD and title sequences. Keep all 91 cycles per selection. |
| G20 | `src/game/hen.rs:51–71` HenPhase::next · `src/game/state.rs:294–308` GameState::set_hen | Remove | P3 | L | Eating phases retain powers of two even though transitions use pattern matching. Move the numeric mapping into test-only conversion, retaining zero for Choose while Zeroable is used. Unlike Direction, the phase is never sampled as a bit set. |
| G21 | `src/game/schedule.rs:3–9` Schedule · `src/game/input.rs:65–67` Controls · `src/game/ranking.rs:2–7,57–62` Score, Ranking · `src/game/state.rs:34–36` GameState | Remove | P3 | M | Pod and C layout on internal schedule and controls exist for the comparison image. Gate those derives and layout attributes like GameState. Restrict direct access to tick and raw input to tracing. Production only needs Zeroable for zeroed_box. Public Score and Ranking have analogous layout commitments even though score files are text. Preserve public trait and layout compatibility unless explicitly retired. |
| G22 | `src/game/ranking.rs:2–6,9–53` Score::award, DigitChange::earns_life · `src/game/native/movement.rs:582–590` collect · `src/game/native/bonus.rs:23` award_bonus | Refactor | P2 | M | Wrapped addition obscures the bound of 19 for a valid digit and the largest award. Express award amounts by bounded construction, use ordinary addition for valid awards, and name the tens, hundreds and life-award places. Preserve a compatibility path for unrestricted bytes if any are accepted. Keep the per-digit changes and carry redraws even when a ten-hundreds award leaves the first digit unchanged. The on-disk comment describes the oracle row, whereas src/scores.rs:8–34,49–63 parse and encode text. |
| G23 | `src/game.rs:40,79–81,86,96,600` Game::step · `src/main.rs:64–136` Session::poll | Refactor | P2 | M | Public mutable keys, name, sounds, timing and ticks allow a host to accidentally invalidate scheduling or consume events twice. Supply focused input, name submission and event-drain operations plus read accessors for the shipped hosts. Keep existing public access where external regression clients require it. Do not replace reusable buffers with per-frame allocations. |

### Gameplay and drawing

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| N01 | `src/game/native.rs:15-33` snapshot!, traced!, `src/game/native/drawing.rs:199-205` draw_caption, `src/game/native/actors.rs:352-355,372-381` probe, unique_direction, `src/game/native/movement.rs:79-87,158-165` player_tile, stop_at_wall, `src/game/native/stages.rs:196-207` stamp, hud_digit | Encapsulate | P2 | H | Addresses and conditionally present parameters turn ordinary calls into two source signatures. The binary already excludes register writes. Move address mappings and snapshot expressions into a test-only trace adapter keyed by named call sites, expanding to direct calls otherwise. Keep all entry, return and scratch effects in the comparison build. Apply this pattern before splitting trace-heavy routines below. |
| N02 | `src/game/native.rs:109-195` run, `src/game/native/menu.rs:41-57,302-305` configure_envelopes, restart_title, `src/game/native/frame.rs:32-44` move_player, play_footstep, `src/game/native/round.rs:114-119` enter_score | Remove | P2 | H | Some dispatch steps exist only to charge a return, jump or preconfigured envelope cost. Move these trivial actions into the corresponding dispatch arms or table of timed transitions, following the existing six-cycle EndMovementSound and CommitScore arms. Keep each step individually observable for the host budget check and the EnterScore shortcut. Do not flatten to an uninterrupted call chain. |
| N03 | `src/game/native/menu.rs:15-21` boot, `src/game/native/round.rs:54-66` clear_escape, `src/game/native/scores.rs:259-301` rank_score, flush_keys, disable_escape, `src/game/native/controls.rs:11-31,280-283` display_bindings, validate_binding | Remove | P2 | H | These legacy keyboard operations have no production key data to fetch (`src/game.rs:1048-1055`). Replace implicit empty requests and the production key-table lookup stub with explicit timed keyboard boundaries in G03. Preserve the number of yields, including the rejection beep path and before name entry. |
| N04 | `src/game/native/menu.rs:107-151,184-262` check_player_count, show_instructions, begin_demo, wait_for_start, `src/game/native/controls.rs:62-96,125-145` scan_modifier, check_modifier, check_pause_key, `src/game/native/round.rs:54-66` clear_escape | Refactor | P2 | M | A wildcard or negative test silently maps unrelated phases to four players, quit, the other screen or the score path. Pass the specific count, modifier, pause check, screen or destination from the exhaustive dispatch match. Keep key scan order, including no timeout decrement until the fourth miss. |
| N05 | `src/game/native/controls.rs:243-284` validate_binding | Refactor | P3 | M | Desktop mode erases a computed column conflict to suppress the BBC matrix rule. Compute an effective column conflict separately for both the rejection and cycle decisions. Keep the scan and its raw row and column costs even on desktop. |
| N06 | `src/game/native/drawing.rs:9-112` key_label, `src/game/native/controls.rs:62-96` scan_modifier, check_modifier | Encapsulate | P2 | M | Modifier identity is encoded twice as 0/1. Label lookup mixes keyboard encoding, timing and output, including subtraction by 80. Decode to modifier, printable, ordered special label with index, function number or unknown in input. Use is_ascii_graphic and b'0' plus the function index. Keep unknown-key costs and the exact quoted output. |
| N07 | `src/game/native/menu.rs:23-39,59-76,172-182,233-244` initialise, set_palette, display_high_scores, wait_for_start, `src/game/native/stages.rs:15-21,414-434` draw_level, initialise_players, `src/game/native/controls.rs:111-119` reject_binding | Encapsulate | P2 | M | Inline command bytes, including the repeated 5, clear, reset and bell, hide presentation effects. Name these byte sequences in the display interface and keep ordered emission. Iterate PALETTE with enumerate().rev() instead of indexing a separate 16-entry range. |
| N08 | `src/game/native.rs:66-106` PixelPosition, pixel_position, select_sprite, `src/game/native/drawing.rs:159-197` next_row, draw_tile, `src/game/native/sprite.rs:7-65` xor_sprite | Encapsulate | P1 | H | Coordinate inversion, half selection, band stepping, off-board fold and packed XOR span three modules. Put packed position and row progression with Mode 2 and provide a clipped XOR operation returning timing facts. Keep row order, the last-row exception, page crossings and costs for clipped set pixels. |
| N09 | `src/game/native/actors.rs:142-224` draw_player, draw_bird, draw_character, draw_hen, animate_lift, `src/game/native/round.rs:168-182` spawn, `src/game/native/stages.rs:196-202,475-487` stamp, title_sprite | Refactor | P2 | M | Lift drawing is duplicated and general sprite routines consume implicit global colour. Share a lift draw routine and pass colour explicitly at the packed drawing boundary. Keep the two different selection and positioning orders, hen left extension and extra title charge. Mirror final colour where observed by the oracle. |
| N10 | `src/game/native/stages.rs:15-195` draw_level | Refactor | P1 | H | One method clears, initialises, builds terrain, overlays items and seeds actors. Replace the boolean terrain loop with ordered platform and ladder passes over named spans. Isolate per-kind item placement and actor setup. Compare item indices against the slice length before narrowing for storage. Preserve the overlap erase, last-element costs, both pass adjustments and pickup order. |
| N11 | `src/game/native/stages.rs:208-354` draw_hud, `src/game/native/round.rs:43-52` start_level, `src/game/native/menu.rs:264-274` demo | Refactor | P1 | H | Rendering resets the gameplay timer. Separate timer initialisation at the same point in level setup, including demos, from drawing the three digits. Pass the derived difficulty cost explicitly and preserve the cap. |
| N12 | `src/game/native/stages.rs:208-409,502-526` draw_hud, player_panel, draw_life, `src/game/native/players.rs:17-27` load_player, `src/game/native/scores.rs:42-65` score_digit, `src/game/native/countdown.rs:18-23,45-71` Counter::column, countdown | Refactor | P2 | M | Initial and incremental rendering independently derive panel, score, bonus, timer and life coordinates. Use shared HUD geometry and iterate visible digits, with a derived player origin instead of cached score_x. Keep six visible digits, the two distinct life cutoffs and the four-pixel difference between full-panel and active life origins. |
| N13 | `src/game/native/players.rs:5-15,42-54` init_player, reset_state, `src/game/native/round.rs:68-75,190-197` next_level, spawn, `src/game/native/menu.rs:264-267` demo, `src/game/native/stages.rs:264-270,414-441` draw_hud, initialise_players, title_screen | Refactor | P2 | M | Layout count and player limits are repeated as 8 and 4. Level display and starting bonus separately increment the level. Use LAYOUTS length, PLAYER_SLOTS, a shared wrapping level number and a difficulty-to-hen-count match preserving layout counts at 0 and 2. Do not let demo layout selection reset difficulty. |
| N14 | `src/game/native/actors.rs:17-120` check_platform, `src/game/native/movement.rs:40-64,89-156,166-224,226-298,301-349` TILE_SIZE, shifted_tile, walk, climb, grab_ladder, land | Refactor | P1 | H | Side collision uses 8 and 136 where tile movement names the signed boundary. Define shared tile, alignment and wrap thresholds and isolate side-probe row selection from cost accounting. Keep the differing 128–135 behaviour, exact-platform versus combined terrain checks, and asymmetric side limits. Share the down/up ladder probe rule for walk and climb only. |
| N15 | `src/game/native/movement.rs:301-361,404-476` land, over_lift, jump, fall, ride, `src/game/native/frame.rs:57-69` check_death, `src/game/native/movement.rs:362-403` board_lift | Refactor | P2 | H | Boolean arguments select different contact rules or just different costs. Use named contact contexts or pass the current action explicitly, separating lift overlap from its branch cost. Use match on signed height relative to zero and lift height relative to feet, retaining per-arm costs. Name the shared 220 ceiling, 17 foot offset and lift contact span. Preserve the jump-only top contact, equality before descent and moving-slot correction. |
| N16 | `src/game/native/movement.rs:344,397,411-414,433-435,448-451` land, board_lift, jump, fall, `src/game/native/actors.rs:303-338` move_duck | Refactor | P3 | M | Bit reinterpretation, bounded conversion and true wrap look alike. Use cast_signed for the wrapping lift displacement and explicit bounded signed conversions for capped speeds. Replace wrapping negation or increments with ordinary arithmetic only on proven bounded paths (duck starts at zero and accepts only −5 through 5, player offsets are 0 through 7). Keep coordinate wrapping in bounce tests and preserve arbitrary test inputs outside those bounds. |
| N17 | `src/game/native/movement.rs:522-594` check_pickup, collect, `src/game/native.rs:180-181` run | Refactor | P2 | H | The pickup kind is stored implicitly in the continuation and looked up again for the index. Use a typed pending pickup with position, kind and index for the sound handoff, or a single collection continuation deriving both fields from the unchanged tile. Keep the egg decrement before sound, removal and award after it, and grain freeze after scoring. |
| N18 | `src/game/native/actors.rs:226-265,352-355` read_tile, store_tile, tile_index, probe, `src/game/native/timing.rs:49-56` tile_index, tile_access | Encapsulate | P2 | M | Board access timing is coupled to the actor module even for level construction and player probes. Put timed reads and writes next to board operations, calculating the row and index once and charging a named read or write cost. Keep y-before-x out-of-bounds checks and the distinction between page crossing and absolute second-page access. |
| N19 | `src/game/native/actors.rs:194-224,268-301,303-350` animate_lift, update_birds, move_duck, `src/game/native/timing.rs:31-37` duck_pursuit, lift_step | Refactor | P2 | M | Lift reset height 224 appears in both movement and timing, and the bird scheduler also owns a clock tick. Return the pre-reset crossing fact from lift advancement and separate scheduled dispatch from duck steering. Compute steering with named axis bounds, retaining the extra charge for rejected acceleration and the pre-move facing choice. |
| N20 | `src/game/native/actors.rs:427-576` choose_direction, move_hen | Refactor | P2 | H | Selecting direction mutates a hen twice, and eating repeatedly reloads the same slot. Return the chosen direction and phase together, snapshot one hen for the eating probe, and explicitly handle lowering, pecking and raising phases instead of a catch-all. Preserve pre-step peck initiation, grain removal before erasure of the old hen and the updated phase used for peck timing. |
| N21 | `src/game/native/actors.rs:583-638` collisions, `src/game/native.rs:35-39` probe_height | Refactor | P3 | M | Probe offsets, asymmetric ranges and cost tuples obscure the two hitboxes. Name the hen and duck limits and extract their distinct timed contact checks. Continue scanning after hits and preserve horizontal rejection costs, per-hen deaths and wrapped vertical adjustment. |
| N22 | `src/game/native/bonus.rs:11-52` check_bonus, award_bonus, `src/game/native/countdown.rs:86-145` advance_clock, decrement_bonus | Refactor | P2 | M | A negated boolean equality and duplicated trailing-digit cases obscure the cadence. Compute finished once and use inequality with the continuation flag for the extra cycle. Match the ones digit as zero, five or other with separate costs for timer and award. Move test-byte versus production-bool completion behind a state method. |
| N23 | `src/game/native/scores.rs:16-40` add_score | Refactor | P3 | L | Only the trace needs a different call mechanism on carry. Use one production redraw per change, then add the carry-specific terminal or intermediate charge. Keep trace call and post-call register effects conditional, including the hidden leading digit. |
| N24 | `src/game/native/scores.rs:83-100,101-162,163-257,259-291,309-330` seed_scores, find_score, insert_score, show_scores, rank_score, copy_name | Refactor | P2 | M | Storage indices repeatedly become one-based byte ranks and back, with zero meaning no active name. Seed via a named default ranking, use a zero-based optional pending index in production and derive rank at display or trace time. Derive the last row from rankings length, share row ordinate calculation and use byte literals for spaces and digits. Preserve strict greater-than insertion, all-space zero rows, byte widths and every prefix cost. |
| N25 | `src/game/native/sound.rs:48-109` movement_sound, `src/game/native/bonus.rs:42-51` award_bonus, `src/game/native/movement.rs:546-568` check_pickup | Refactor | P2 | M | Sound design values are scattered across gameplay and intertwined with queue submission. Move note construction and the pitch curve into pure sound functions using the existing Note representation. Preserve no-sound paths, branch costs, immediate versus queued commands and the extra pitch decrement when age exceeds base. |
| N26 | `src/game/native/frame.rs:46-85` update_actors, check_death, check_level, `src/game/native/round.rs:86-151` lose_life, retire_player, next_player, `src/game/native/movement.rs:89-156,226-298,362-403` walk, grab_ladder, board_lift, `src/game/native/actors.rs:17-120,383-425` check_platform, select_direction | Encapsulate | P2 | H | Many variable costs remain distributed as instruction-sized increments despite the existing timing module. Extract one outcome-based cost function at a time for branch-heavy paths. Keep charges on the same side of each traced call or suspension and preserve repeat probes, random retries and inactive-slot iterations. Do not replace transparent fixed charges with a constant per instruction. |

### Synthesis, display and loader

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| M01 | `src/audio.rs:17–61,66–72,83–107,142–150` Envelope::load, advance, Voice::service, Synth::service | Refactor | P2 | M | The inactive voice uses envelope zero, loading subtracts one and decoding repeats every service. Decode the three 14-byte records once into named peak, hold and stage deltas. Store an optional validated envelope selection when a note starts. Keep envelope two distinguishable for timing. A previously selected silent voice still contributes service cost even when Voice::service returns early. Preserve signed increments and biased targets. |
| M02 | `src/audio.rs:68,92–99,160–174` Voice::service, Synth::service and `src/loader_audio.rs:35–40` commands | Remove | P2 | L | Remove duplicate little-endian pitch indexing and the widen-to-u32 then narrow-to-u16 divider path. Share a u8 pitch lookup over 256 two-byte chunks returning u16. Keep the loader-only subtraction of two outside the lookup and noise outside the tone table. |
| M03 | `src/audio.rs:112–193` Synth::new, service, apply_events and `src/chip.rs:2–5,37–53` Chip::write, `src/loader_audio.rs:5–49` commands | Encapsulate | P1 | H | Service code reads two mutable register arrays and reconstructs chip bytes that the chip then decodes. Give Chip read-only queries and pure latch, continuation and attenuation encoders shared with the loader. Keep scheduled writes separate, including the 25-clock second byte and noise reset. Name service latency cases and the initial 1600-clock phase. Preserve queue order, compare against applied state and service before writes at the same clock. |
| M04 | `src/game.rs:1069–1101` Game::advance_frame and `src/audio.rs:75–107,204–207` Voice::enqueue, service, service_time | Refactor | P1 | H | A duration unit is independently priced as 50 ms and five services. Put nominal service count and flush discount on Note, using a shared 10 ms service unit. Keep launch overhead, event timestamp rounding, simulation backpressure and device playback separate. Preserve the existing nonzero duration precondition for flushing notes. |
| M05 | `src/audio.rs:204–207,244–258,281–299,332–338` SERVICE, service_time, Output::sample, Mixer::command, sample, start, `src/loader_audio.rs:35,80–98` commands, LoaderAudio::next, `src/native/sound.rs:121–128` format, `src/web.rs:26,52` FRAMES, Browser::new | Refactor | P2 | M | Rates, centiseconds and frame counts share bare integers. Source chip Hz, loader Hz and service clocks from named constants. Derive browser frames from its device rate. Derive the loader limit from the last field in `src/intro.rs:4–11` FIELDS and 50 Hz. Preserve floor preroll, strict next-service rounding even on a boundary, and independent residuals for the two resamplers. |
| M06 | `src/audio.rs:263–303` Mixer::new, command, sample | Refactor | P2 | M | An impossible position signals skip and is divided and cast before checking. Store an optional active loader position, test completion in u64 before indexing and retire it on skip or exhaustion. Keep running and preroll independent. Begin may arrive during loading and repeated Begin resets preroll. |
| M07 | `src/chip.rs:136–148` Chip::gameplay_start | Remove | P3 | L | A temporary heap vector holds exactly 13 decoded words. Decode into a fixed array with from_fn and destructure into periods, counters, highs and feedback. Check the embedded size at compile time. Preserve default attenuation and latch. |
| M08 | `src/loader_audio.rs:5–50,80–92` commands, LoaderAudio::next | Refactor | P2 | M | Step ranges, noise times, note index and special events are aligned by hand. Pair each segment end with its noise time and pitch rule, carrying the previous end. Replace the slice peek and unwrap with Peekable::next_if. Keep the first two steps sharing n=0, exact event order and modulo pitch. The capacity hint is separate from the event count. |
| M09 | `src/display.rs:17–30,54–105` Display::desktop, update and `src/game/mode2.rs:2–16` WIDTH, BAND_BYTES, offset | Encapsulate | P2 | M | A byte band and output row both happen to be 640 units. Chunking drops remainders and the dirty mask assumes exactly 32 bands. Bind the source size and band count to the engine geometry, validate once, and factor the two destination writes around the same logical row and column. Keep the independent stride units, first-frame black writes and clean-frame early return. Coordinate with Windows repaint eligibility. |
| M10 | `src/loader_text.rs:4–40,209–257` glyph, switch | Remove | P2 | L | Two underflows manufacture out-of-range indices to request blank data. Use an explicit zero first neighbour for line zero and checked_sub followed by and_then for bytes before the column. Preserve the row-20 guard and distinct zero versus space fallback. Saturating subtraction would incorrectly repeat the first byte. |
| M11 | `src/loader_text.rs:44–58,71–104,121–205` cell, boot, instructions | Refactor | P2 | M | Each text pass mixes beam timing with cell content. Extract first-visible-field predicates for boot and instruction glyphs and a header-row painter. Compute the two-dot mask once in cell. Keep independent foreground and background contributions for mixed dots, control codes occupying columns, parity and split-character reveals. |
| M12 | `src/loader_text.rs:60–69,209–273` BOOT, switch | Encapsulate | P3 | M | The last command is fetched by BOOT slot 7 and row numbers double as selectors for byte ranges and padding. Share a named command slice and carry each range and pad byte with its row. Keep the split line exclusions and MODE 5 decode local to this transition. |
| M13 | `src/loader_logo.rs:59–97,142–184` Canvas::logo, rays and `build.rs:5–23` logo_vertices | Refactor | P2 | M | Fan and strip bases depend on generated ring lengths. Name ring slices including the extra endpoint. Pair each ray with its reveal field and first-field clip instead of a second indexed table and index match. Share the identical point projection within Canvas. Preserve both rays at 593, strip closure and Euclidean rounding. |
| M14 | `src/loader_logo.rs:186–258` draw | Refactor | P3 | M | The reveal and erase passes scan a full text rectangle to clear one side of a row boundary. Iterate limits with enumerate and fill the prefix or suffix slice for each row. Separate final palette expansion from scene composition. Preserve the field-506 exception and field-522 pixel exclusions. |

### Session, operating systems and WebAssembly

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| P01 | `src/main.rs:38–64,82–94` Session, new, poll and `src/intro.rs:20–31` Intro::skip, pending, display | Refactor | P2 | M | The caller predicts a redraw separately from rendering, computes a field twice and supplies a fictitious maximum time to skip. Let one intro advance operation return changed and complete independently. Skip targets the final scheduled field and still queues SkipIntro every time. Preserve the separate Space poll after Escape, the deadline reset and the fact that completion need not redraw. Keep the loader flag observable by the existing replay. |
| P02 | `src/main.rs:95–118` Session::poll and `src/game.rs:393–403` Game::entering_name, echo_name | Refactor | P2 | H | Input sampling, name editing and drawing are interleaved. Sample the name-request predicate once before scanning, extract an editor accepting one edge at a time, and echo only after the scan if still unsubmitted. Preserve the exact KEYS order, simultaneous keys including those after Enter, ASCII folding, Backspace and the eight-byte limit. Do not switch to host text input. |
| P03 | `src/main.rs:120–138` Session::poll and `src/game.rs:1151–1158` Game::advance_frame | Encapsulate | P1 | H | The host infers audio startup and two clocks from public tick counts and the post-step delay. Extract a due-step method with a named pre-step playback state and snapshot the resulting delay once. Keep Begin before stepping when ticks equals one and simulation time is zero, offset sounds from the old simulation time, and advance the wall deadline even during menus. Never cap catch-up, force a positive delay, rescan midway or present intermediate frames. Coordinate with any engine tick/API changes. |
| P04 | `src/main.rs:55,202,285–308` Session::new, open_window, run_session, `src/native/window.rs:58–59,181–191` Window::open, draw, `src/console/kms.rs:97–101,184–200` Display::open_card, scale and `src/repaint.rs:25–51` paint | Refactor | P2 | M | Frame dimensions are independently encoded in allocation, resize, source strides and output eligibility. Source full and compact dimensions and band height from display constants, with conversions at host calls. Keep the 160-wide logical scale distinct from 320-wide compact pixels and 640-wide output. Retain floating-point Win32 rounding and integer KMS centering. |
| P05 | `src/main.rs:214–312` run_session, `src/native/mod.rs:9–74` run and `src/web.rs:83–101` poll | Refactor | P2 | M | Each loop separately drains commands and consumes completed saves. Extract portable presentation from run_session and put ordered completion delivery on Session or Game using two narrowly typed sinks. Keep audio dispatch first, keys then scores even on error, the last title update, platform-specific error handling and wait-before-present. Keep native command batching and browser dirty accumulation. Do not introduce a window hierarchy. |
| P06 | `src/keymap.rs:96–117,130–141` ACTIONS, parse, encode and `src/web.rs:106–114` action | Refactor | P2 | M | An address comment and raw slot indices stand in for the five controls. Share the engine's ordered action mapping with the INI codec and touch lookup, retaining the numeric external order and Space fallback for an unmapped code. Keep the public array boundary for compatibility. Destructure the five Some values after parsing to make completeness explicit without a scan and unwrap. |
| P07 | `src/keymap.rs:121–128` load, `src/scores.rs:38–47` load and `src/storage.rs:12–25,48–54` directory, save | Refactor | P3 | L | Both codecs duplicate missing-file handling and invoke boot restoration. Centralize optional UTF-8 reads in storage, preserving NotFound alone as absence. Keep the distinct invalid-data errors and game-facing wrappers used on restart. This can precede consolidating completion delivery. |
| P08 | `src/scores.rs:8–34,49–62` parse, encode | Refactor | P2 | M | A synthetic previous score of eight nines and repeated field widths couple validation to a literal layout. Compare with an optional previous digit string or validated Score, taking lengths from the actual fields. Keep exact decimal width, leading zeros, ties, comma-bearing names, trailing-space handling and rejection of extra lines. Coordinate with any Score representation change. |
| P09 | `src/storage.rs:48–54` save | Encapsulate | P3 | L | The parent unwrap and same-directory replacement assumption are implicit in a general path API. Bind saves to a directory plus known filename or explicitly check for a parent before creating directories. Preserve the successful write-before-rename sequence. Changes to collision, temporary-file cleanup or durability policy would be separate behaviour changes. |
| P10 | `src/native/files.rs:11–52` Directory, variable, user, path | Encapsulate | P2 | M | A bare Vec alternates between terminated and unterminated UTF-16 and path assembly pops an assumed NUL. Keep the directory terminated and construct child paths from a checked prefix without the final terminator, with one private constructor for terminated names. Preserve current UNC and drive acceptance, environment fallback and Unicode handling. Measure compact size before adopting broader std path machinery. |
| P11 | `src/native/files.rs:53–142` Directory::load, save | Encapsulate | P1 | M | Manual handle closing is repeated across paths in broad unsafe blocks. Give successful CreateFileW calls an owner immediately and scope unsafe operations around actual I/O. The writer must explicitly consume its handle and check CloseHandle before replacement, avoiding a second close. Keep file sharing, missing-file semantics, short-write rejection and temporary deletion on failed replacement. |
| P12 | `src/native/window.rs:30–55,86–90` Window::open, title, `src/native/mod.rs:15–34,52–66` run and `src/native/files.rs:16–24,36–41` variable, Directory::user | Encapsulate | P1 | M | Safe functions take arbitrary pointers for strings that Windows reads. All present callers supply literals. Accept a closed title or environment-name enum resolving to wide literals inside the boundary, or a validated terminated wide slice. Keep the same title precedence and lifetime through synchronous calls. |
| P13 | `src/native/window.rs:15–35,74–75,91–118,157–164` State, Window::open, down, pressed, present, procedure | Encapsulate | P2 | M | The nine-bit scan mask, repeated 512 lengths and virtual F4 literal are disconnected. Define the scan capacity from the extended-key width, decode LPARAM once and name the virtual key. Group previous and pressed by scan if convenient, keeping callback-owned held cells separate. Preserve the edge snapshot before message pumping, including its one-poll lag and system-key handling. |
| P14 | `src/repaint.rs:5–62` bands, paint, `src/native/window.rs:97–110` Window::present and `src/main.rs:285–297` run_session | Encapsulate | P2 | H | Both Windows presenters separately prove that a compact slice, client width and dirty mask belong together. Return eligible repaint data from Display with the verified width and bands. Isolate contiguous mask runs from GDI, including a run ending at bit 31. Keep the 20-band fallback, failed-copy fallback, unchanged-size check and full expose source. Depends on shared geometry. |
| P15 | `src/native/sound.rs:98–177,195–204` Render, render, format, play | Encapsulate | P1 | H | Format validation returns a function pointer while channel count and sample rate travel independently. Bind those values in a validated device format and keep mix-format allocation and release in one initialization scope. Preserve Initialize and free ordering, supported widths, block alignment checks, the rate limit and exact unaligned writes. Keep the existing format/render call contract available to native buffer comparisons. |
| P16 | `src/native/sound.rs:38–95,186–194` Playback::start, drop, audio_worker, play | Encapsulate | P2 | M | The same event signals successful startup and early worker exit, differentiated by an atomic flag. Encapsulate ready notification and stopped publication on Shared and name the startup wait. Preserve release/acquire ordering, final notification even on COM failure, the 100 ms stop check and join on drop. Keep audio failure nonfatal. |
| P17 | `src/web.rs:6–23,40–47,94–100` read, write, Browser::new, poll | Encapsulate | P2 | L | Numeric storage slots are repeated on read and write. Name the two slots at the import boundary and give the 512-byte transfer bound one name. Preserve the JS mapping, lossy decode, oversized-record rejection by the host and no write on encode failure. |
| P18 | `src/web.rs:59–137` init, key, clear_keys, poll, action, pixels, frame_changed, samples | Encapsulate | P2 | M | Unmangled exports rely on the Rust ABI. Declare the external calling convention explicitly and keep index decoding local to the exports. Compare the emitted Wasm function signatures, bool values and pointer widths before accepting. Preserve the existing valid index domains, dirty reset on pixels and mixer advancement on samples. |
| P19 | `src/web.rs:25–54,67–90` Browser, new, key, clear_keys, poll and `src/console/terminal.rs:39–68,135–160` Keys::new, feed, Terminal::read_keys, down, pressed, quit | Refactor | P3 | M | Both adapters independently latch rising edges into parallel held/pressed arrays. A small fixed-size key state with feed, clear_edges and reset can share the transition rule. Keep Linux clearing before reads, browser clearing after polling, repeat suppression, release within a poll and browser blur reset. Exclude native Windows because its snapshot timing differs. |

### Cross-cutting and adversarial review

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| X01 | `src/game/native/timing.rs:59–62` direction_scan | Refactor | P3 | L | The highest visited bit is expressed as register width minus leading zeros. Where the supported compiler offers it, use mask.bit_width().max(1) with the existing population count. Compare all 256 costs, including the empty mask. Keep the current expression if the toolchain floor precludes it. |
| X02 | `src/game.rs:265–294` Game::set_player_score, binding and `src/game/ranking.rs:5–7` Score | Encapsulate | P2 | M | Public callers must infer the decimal invariant and valid binding range from assertions or indexing. Provide checked construction for host scores and a checked slot conversion at host ingress. Document the panic contract on compatibility methods and leave their current failure behaviour intact. Do not clamp invalid scores or silently redirect invalid slots. |
| X03 | `src/native/sound.rs:16–23,68–71,195–204` Shared, Playback::submit, play | Refactor | P3 | H | The audio worker holds the command mutex during mixer updates, including potential queue allocations. Swap the whole batch into an empty reusable local Vec under the lock and drain it outside. Keep the snapshot after GetBuffer, preserve arrival order and defer new commands until the next buffer. Require equivalent batch traces under concurrent submission before adoption. Keep the current lock if its blocking interval affects observable scheduling. |

## Justified exceptions

### Game host and state

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| RG01 | `src/game.rs:143–154,265–276` Note::command, Game::set_player_lives, set_player_score, kill_player | Retain | P3 | H | Compatibility seams used by tests/production_route.rs:31,73 and src/scores.rs:91–95 through the separately built library. A simple cfg(test) would break those clients. Keep thin adapters separate from ordinary play. |
| RG02 | `src/game.rs:295–315` Game::boot · `src/game/state.rs:34–36,155–165,189` GameState · `src/game/board.rs:4–19` Board::clear | Retain | P3 | M | Safe zeroed heap allocation avoids constructing a large screen-bearing aggregate on the stack. The board has 500 typed cells in production. Its 512-byte padding and the 64 KiB cast are test-only. Preserve the meaning of zero variants. |
| RG03 | `src/game/board.rs:21–41,65–99` Board::offset, tile, set, Tile::with_ladder, platform, ladder · `src/game/player.rs:26–52` PlayerRecord::reset_pickups, collected, collect | Retain | P3 | M | Row-major indexing and typed terrain are appropriate. Keep the nonempty ladder merge rule. Two 16-slot boolean groups represent independent pickup kinds with overlapping item numbers. The largest grain layout uses every slot. |
| RG04 | `src/game/actors.rs:13–25,50–107,120–141` DuckPose::faces_right, flap, Duck::spawn, set_released, released, pose, advance, Lift::reset, moving_slot, advance · `src/game/hen.rs:123–159` HenPose::extends_left, Hen::step, peck · `src/game/player.rs:68–81` PlayerPose::at | Retain | P3 | H | Release survives spawn, lift heights alternate, duck motion adds signed velocity modulo 256, and hen tile changes lag the first half-step. Preserve the Idle downward case, directional peck offsets and exact pose windows. These are typed rules. |
| RG05 | `src/game/rng.rs:4–39` GameRng::reset, set, seed, byte, advance · `src/game/hen.rs:5–38` Direction::from_bit, horizontal, opposite | Retain | P3 | H | One u32 with fixed seed and two taps already isolates the sequence. Direction bits choose legal random moves. Changing bit assignments or consuming fewer rejected samples changes subsequent play. |
| RG06 | `src/game/schedule.rs:11–46` Update, Schedule::new, advance, footstep_due | Retain | P3 | H | The eight slots, reverse scan, restarts and empty turns determine sound and actor pacing. A loop over live hens would change both update order and cost. |
| RG07 | `src/game/mode2.rs:1–65` column_offset, offset, next_row, clear_window, packed_ink, draw_character · `src/game/state.rs:481–496` SpriteColour::mask | Retain | P3 | H | Interleaving, band transitions, two-pixel clears, glyph clipping and distinct XOR yellows are observable. Keep these primitives at the packed screen boundary when implementing G09. |
| RG08 | `src/game/assets.rs:2–13,33–1036,1147–1165` Layout, LAYOUTS, Sprite, SPRITES, PALETTE, DEATH_NOTES | Retain | P3 | H | Ordered spans, row strides, per-asset read surcharges and pitch-duration pairs are fixed source data. Addresses are absent in production. Keep timing metadata alongside the asset it follows. |
| RG09 | `src/game/input.rs:3–17,27–34,51–63` FixedKey, Bindings::storage_code, MatrixKey::from · `src/game/ranking.rs:27–54` Score::award | Retain | P3 | M | Keyboard matrix nibbles drive real conflict rules. Complementing keys is compiled away in release. Right-to-left digit events, including hidden places, drive redraw, lives and cycle costs. Keep that observable sequence through G15 and G22. |

### Gameplay and drawing

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| RN01 | `src/game/native/frame.rs:7-30,46-85` read_clock, poll_pause, update_actors, check_death, check_level, `src/game/native/round.rs:136-151` next_player | Retain | P1 | H | The clock boundary follows lift, birds, life and collision updates. Death precedes completion, completion precedes quit. Visiting each unused player slot costs time. Preserve these transitions, including the 50-cycle clock return. |
| RN02 | `src/game/native/timing.rs:5-135` player_input, player_pose, duck_pursuit, lift_step, PAGE_SIZE, page_crossing, sprite_pixel, tile_index, tile_access, direction_scan, hen_step, hen_peck, score_comparison, score_digit, direction_probe, countdown_digit, PLAYER_SELECTION_POLLS, player_poll, DELAY_STEPS, GROUP, STEP_COST, GROUP_COST, delay_cost, menu_delay, `src/game/native/menu.rs:92-151,328-345` start_timeout, poll_players, check_player_count, advance_delay | Retain | P1 | H | These are explicit cost models. Population counts, page tests, 25,600 polls and grouped 65,536-step delay arithmetic replace loops. The saved 16-bit progress only stores unfinished steps. Keep minimum one step, group boundaries, overshoot and final return. |
| RN03 | `src/game/native.rs:35-39` probe_height, `src/game/native/movement.rs:48-64,362-403` shifted_tile, board_lift, `src/game/native/actors.rs:578-638` collision_delta, collisions | Retain | P1 | H | A wrapped vertical probe subtracts one extra pixel. Crossing count can be two with unchanged tile. Byte displacement spans the wrap seam. Ordinary subtraction, Euclidean tile normalisation or saturating positions would change edge collisions and timing. |
| RN04 | `src/game/native/actors.rs:357-425` Directions::{insert, remove, sample}, unique_direction, select_direction, `src/game/native/players.rs:56-69` random_byte | Retain | P1 | H | The exact direction bits determine the selected outcome, scan cost and number of shared random draws. Keep rejection sampling and the 37-cycle draw. Do not substitute uniform choice, an arbitrary retry limit or an independent random stream. |
| RN05 | `src/game/native/countdown.rs:4-84` Counter::{digits, column}, DigitChange, decrement, countdown, `src/game/native/scores.rs:16-65,101-162` add_score, score_digit, find_score, insert_score | Retain | P1 | H | Right-to-left decimal changes determine XOR order, hidden digit costs, life requests and zero rollover. The comparison prefix affects time even though ordering alone determines placement. Fixed-size arrays and copy_within are appropriate. |
| RN06 | `src/game/native/players.rs:5-15` init_player, `src/game/native/round.rs:68-75,86-92` next_level, lose_life, `src/game/native/stages.rs:488-501` award_life | Retain | P1 | H | Wrapping level 255 before the bonus cap and modulo life updates preserve edge states. Saturating or widening these counters silently changes continued play. |
| RN07 | `src/game/native/sound.rs:8-46,69-85` play_death_note, movement_sound | Retain | P1 | H | A remaining slice and split_first avoid a byte pointer. The queue owns the submitted note on stalls. Preserve pitch wrap including the extra subtraction and the distinct first-note charge. |
| RN08 | `src/game/native/drawing.rs:177-197` draw_tile, `src/game/native/sprite.rs:7-65` xor_sprite | Retain | P1 | H | The off-board high-bit fold, packed mask, checked destination and XOR erase are compatibility behaviour. A row iterator with remaining length correctly avoids advancing beyond the last row. Clipping must still charge set pixels. |

### Synthesis, display and loader

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| RM01 | `src/chip.rs:16–134` Chip::new, write, advance_dividers, accumulate, sample, filter, loader_start | Retain | P1 | H | The latch protocol, four parallel divider lanes, noise taps, zero-period reload, captured phase and elapsed-edge settlement model real sound behaviour. Keep channel addition order, f32 mix, f64 filter and one accumulation per internal sample. Fused multiply-add or bulk summation can alter bits. |
| RM02 | `src/audio.rs:217–259,309–369` Output::new, schedule, process_events, sample, start, render_samples and `src/loader_audio.rs:62–102` LoaderAudio::new, sample_at, next | Retain | P1 | H | The cached deadline avoids per-clock queue checks. FIFO, phase carry, source repetition, signed loader quantisation and command drain per callback are observable. Keep format dispatch outside the sample loop. Do not sort events, interpolate or use wall time. |
| RM03 | `src/display.rs:2–14,34–105` color, decode, Display::compact_frame, dirty_bands, update | Retain | P1 | H | Byte permutation targets actual browser memory order. The lazy expansion table, exact old-byte comparisons and band mask serve the two output scales. Keep the verified scale whitelist and full-resolution fallback. |
| RM04 | `src/intro.rs:4–47` FIELDS, Intro::display, `src/loader_logo.rs:8–57,99–140` Canvas::span, triangle, clipped_triangle, text, banner, `src/loader_text.rs:4–41,107–119,209–273` glyph, INSTRUCTIONS, switch | Retain | P1 | H | Sparse change fields and blank flashes, inclusive integer triangle edges, seven visible font rows, teletext smoothing, mosaic spacing and transitional scan patterns describe recorded pixels. Preserve these tables and formulas locally. A generic BBC OS or graphics interpreter would add unused behaviour. |

### Session, operating systems and WebAssembly

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| RP01 | `build.rs:3–49` logo_vertices, main | Retain | P3 | H | Projection, the extra 354-degree vertex and the 300-degree exception encode actual image differences. Fixed radii bound byte coordinates. Build-time generation keeps this out of the frame loop. Retain the line 39 return. It appears redundant on macOS because the following Windows block is compiled out, but prevents a Windows build host from embedding an icon for a non-Windows target. |
| RP02 | `src/main.rs:1–36,143–208` module gates, wait_for_poll, main variants, run, open_window | Retain | P3 | H | The 10 ms cadence skips missed host polls separately from simulation catch-up. Disabling minifb throttling preserves key freshness. The compact CRT entry and target gates are deployment choices. |
| RP03 | `src/keymap.rs:9–94,105–113` keyboard!, Key, SCANS, KEYS, NAMES, named_keys, parse | Retain | P3 | H | One declaration generates synchronized columns. Compact names, physical scans and BBC matrix numbers serve distinct consumers. Ordering, reserved H and duplicate checks affect input and saved bindings. |
| RP04 | `src/storage.rs:3–25` data_root, directory and `src/console/mod.rs:8–48` Console methods | Retain | P3 | M | The pure OS-path selector expresses real fallback rules despite also facilitating tests. Console wrapping preserves display-before-terminal destruction, input ordering and stderr reporting. |
| RP05 | `src/console/kms.rs:11–182` Card::as_fd, Frame::new, Display::open, open_card, activate, present, drop | Retain | P3 | H | DRM ownership, clone routing, nonblocking events and two-frame XOR selection describe actual scanout. Pending and dirty are independent. Blocking on every flip or collapsing the flags could throttle the game. |
| RP06 | `src/console/kms.rs:184–207` scale | Retain | P3 | H | Explicit little-endian XRGB output, byte pitch, integral replication and untouched padding and margins are part of the device contract. |
| RP07 | `src/console/terminal.rs:5–37,54–68,79–181` stop, checked, code, Keys::feed, Terminal::open, activate, read_keys, quit, drop | Retain | P3 | H | The UAPI numbers, high bit and two-byte skip count implement real split medium-raw sequences. Signal handling uses a process-wide stop bit for the single console lifetime. Preserve restoration attempts even after partial activation. |
| RP08 | `src/placement.rs:7–86` enable_dpi_awareness, bounds, center, center_handle and `src/native/window.rs:128–156,165–236` Window::drop, client, procedure, draw | Retain | P3 | H | DPI order, first minifb update, shared icons, scoped window userdata, reentrant borrowing, top-down bitmap masks and margin clearing serve Win32 behaviour. The full-frame bitfields differ intentionally from the partial paint header. |
| RP09 | `src/native/sound.rs:16–117,178–207` Shared, Playback, event, audio_worker, render, play | Retain | P3 | H | Owned wait handles, the worker's single transferred Arc, COM thread affinity, event-driven device frames and one mixed sample replicated per frame have concrete lifetime and timing roles. Avoid casting the output to an aligned typed slice or changing command batch boundaries. |
| RP10 | `src/web.rs:1–11,25–37,83–93,116–137` Browser, APP, poll, pixels, frame_changed, samples | Retain | P3 | H | One thread-local instance and synchronous borrowed memory views match the browser host. The 480 samples at 48 kHz represent one 10 ms block. Pointer lifetime, dirty accumulation and sample delivery are production contracts independent of replay tooling. |

### Cross-cutting and adversarial review

| ID | Source and symbols | Class | Priority | Risk | Reason and decision |
|---|---|---|---|---|---|
| RX01 | `src/native/window.rs:21–35,68–80,128–138,147–179` Window::open, session, drop, procedure | Retain | P2 | H | The single Rc looks redundant because no clone exists. Its non-exclusive stable allocation provides a pointer for reentrant reads while the Window moves. A mechanical change to unique ownership would need a new aliasing and lifetime proof. Retain the userdata detach and try_borrow behaviour. |
| RX02 | `src/audio.rs:117–119,128–130,185–193` Synth::new, apply_events and `src/game/native.rs:17–32` snapshot!, traced! | Retain | P2 | H | The emitted vector and register snapshots are conditional observers with no shipped storage or writes. Keep oracle visibility when moving address metadata. Avoid adding a runtime tracer trait object or constructing temporary register arguments in release. |

## Cross-cutting conclusions and adversarial checks

The independent reviews overlapped in seven places. G03 combines producer and consumer checks, G04 constrains returns, G10 owns caption patching, G11 owns the CR buffer, G15 owns control order, G17 owns motion axes and G19 owns sprite identity. The remaining rows address separate decisions. For instance, G08 changes sound construction, N25 owns gameplay choice, M04 owns duration conversion and M03 owns physical writes.

| Proposed shortcut challenged | Counterexample and required outcome |
|---|---|
| Collapse the phase loop into ordinary calls | A key response can end a frame. A blocked name or seventh queued tone must leave the current request pending. FirstEnvelope and CommitScore also carry persistence effects. Keep the exact points where the host can observe execution. See G03–G07, G13 and N02–N03. |
| Calculate all timing from a single duration | Frame entry, missed interrupts, menu overshoot, bonus fractions, note launch and audio service use different rounding and origins. An event exactly at 10 ms belongs to the following service. Preserve relative ordering even when two events share a timestamp. See G05, G07, M04–M05 and P03. |
| Widen all positions or normalise from pixels | Spawn offsets, a wrapped bottom probe, a two-crossing displacement and lift equality have distinct effects. Recheck 0, 7, 8, 127, 128, 135, 136 and 255, both travel directions, and slot order. See G17, N14–N16 and RN03. |
| Use a scalar score and redraw its final text | Hidden carries can request life and repeated digits still cost cycles. The first differing rank digit matters. Check ties, full rollover, a ten-hundreds award, embedded CR and eight-byte names. See G11, G22, N23–N24 and RN05. |
| Treat test state as the release representation | Test storage complements binding codes, uses a different board and RNG representation and reconstructs pending destinations. Keep both the differential suite and the external production route. The latter compiles the library without cfg(test). See G02, G21, RG01–RG02 and RG05. |
| Cache only final frames or use one host key policy | A clean frame can leave the old dirty mask intact. Consume it only with a qualifying update. Win32 snapshots edges before pumping, the browser accumulates them and terminal reads can split sequences. Check expose, resize, skip, blur and press-release within one poll. See M09, P01, P13–P14 and P19. |
| Simplify sound to the same average waveform | Silent selected envelopes still affect later offsets. Divider halves arrive separately. A register change can interrupt an edge-free run. Compare ordered writes and sample bits across loader handoff, flush, queue saturation and callback partitions. See M01–M08 and RM01–RM02. |

## Implementation sequence and dependencies

Treat this as an ordering of small independent patches. An arrow means the earlier contract should be in place before the dependent edit. The exception rows apply throughout.

1. **Capture the baseline.** Keep current fixtures, oracle, integration clients and target-specific results authoritative. Compare before and after on identical inputs, including the production build. Establish G02 and N01 before moving trace-heavy routines. Isolate G20 and G21 individually. Apply G01 incrementally with each owner.
2. **Make suspension explicit.** G03 → G04, N03, G16 and N17. G05 → G06 → N02 and N26. G03 plus G05 → G07. G12 and G13 belong at the original entry boundaries. G23 → P03 and P05. Keep request retries and scheduler exits in separate patches.
3. **Stabilise input, players and results.** G14 and G15 → N05, N06, P06 and X02. G04 → N04. G18 → N13. G11 and G13 → P02 and N24. G22 → N23 and P08. Keep N22 independent of score carry changes. P07 and P09 can precede P05.
4. **Separate rendering from game effects.** G09 → G10 and N07. G19 → N08 → N09. N18 and N09 → N10. N11 precedes N12. G17 and N18 → N14–N16, N19–N21. Compare the update order of lifts, hens, duck, clock, life and collisions after each patch. X01 is independent.
5. **Isolate sound.** G08 → N25 and M04. G07 and M05 constrain M04. M02 → M03 → M08. M01 and M07 can be verified separately. M05 → M06 and P15. P16 precedes any X03 experiment. Reject a concurrency optimisation if exact scheduling cannot be established.
6. **Finish loader and platforms.** M05 and P01 share the final field. M10–M14 can proceed one at a time against the field recording. P04 → M09 → P14. P12 → P10 → P11 for Win32 strings and files. P13, P17, P18 and P19 are separate host patches. Preserve public and JS signatures and compare actual Wasm exports.

For every patch, run the relevant current unit, oracle and integration checks, including the external production route and last-life path. Compare phase exits, cycles, step lengths, RNG state, player records, ordered sound events, full screen bytes, presented pixels, emitted writes, samples and save text wherever affected. Include the existing loader field, native replay and Web comparison paths. Check both Windows modes, portable Linux, console and browser where applicable. A tolerance in an existing test is insufficient evidence to accept new drift. Compare with the unchanged pre-edit implementation and reject unexplained differences. Keep existing fixtures and expected results unchanged.

## Original audit coverage

All 53 production Rust files and all 436 indexed function definitions were reviewed. No known production Rust source was skipped. Full desktop Clippy checks completed for Intel and Apple Silicon macOS, portable Windows and Linux, native Windows and Linux console. The WebAssembly check also completed. The original source audit did not execute the proposed changes. Subsequent implementation checks are recorded below. External dependencies, non-Rust hosts beyond their Rust contracts, generated binary contents beyond their layouts and excluded test or reference implementations were outside the audit.

## Implementation log

Each row records a successful `cargo test --locked` run on Windows with `CARGO_PROFILE_TEST_OPT_LEVEL=2`. The log contains 85 initial decisions, 15 follow-up increments, a baseline and a formatting check. Each run passed 47 tests, including the independent oracle, production route and last-life path. The standard suite skips two benchmarks and the Web reference generator. The generator was run separately.

The rows follow execution order. Changes with shared owners were revisited after their prerequisites were in place. Native Windows tests also ran for the Win32 changes. Browser-specific changes were checked against the original native recording and exported function signatures. Full platform checks were repeated after formatting.

Two intermediate failures influenced the implementation. G14 initially prevented the keyboard fixture from injecting all 256 character bytes. The comparison configuration now reads the injected RAM table while production uses the shared asset. P19 exposed a name collision between a key variant and the const generic in the Wasm build. Naming the capacity `COUNT` resolved it. The tests and their expected data stayed unchanged.

| Change | Verified increment |
|---|---|
| Baseline | c9f9d87 also passed the unmodified debug suite with 47 passing and three ignored. |
| G20 | Hen phases use sequential variants with the oracle encoding confined to tests. |
| G21 | Internal Pod and layout derives are test-only. Public score layouts remain compatible. |
| G02 | Native frames dispatch directly. The interpreter selector, staging hooks and comparison entry exist only under cfg(test). |
| N01 | Static traced calls use named sites in a test-only address map. Dynamic offsets still use their enclosing call base. |
| G03 | Host issuance derives the service phase from its payload and records the continuation together. Keyboard barriers are explicit. Name and audio retries keep their payload. |
| G04 | Menu and spawn destinations are restricted in production. The oracle retains its raw menu slot for fixture injection. |
| N03 | The key table is now a timed keyboard barrier. Only the comparison adapter emulates the table pointer. |
| G12 | Shortcut history and per-player score eligibility are grouped. Both edges are sampled at frame entry. |
| G13 | Saved bindings and rankings are consumed together after default initialization. CommitScore remains the publication boundary. |
| G05 | Extracted clock reads, spawn reset, delayed presentation and fractional bonus timing. Floor, ceiling and nearest conversions remain distinct. |
| G06 | Frame entry captures play and bonus status once. The completed-phase decision uses ControlFlow and leaves blocked requests separate. |
| G07 | Tone admission returns a timed event or a retry interval. Queue aging precedes prompt delays. |
| G01 | Grouped sound pacing and queue state independently from the output mixer and shortcut history. |
| N02 | Folded trivial jumps and call charges into individual dispatch arms. Each remains separately interruptible. |
| N17 | Both trace destinations use one collection routine deriving kind and index from the unchanged board after sound. |
| G16 | Ordered keyboard lookup and host scan responses are isolated. The first element alone determines the optional scan result. |
| N26 | Platform probe height and direction costs moved to timing. Charges remain before the tile read. |
| G23 | Session uses game input, submission, drain and timing methods. Public fields remain for compatibility. |
| G14 | Character lookup shares the immutable keyboard asset. Only the oracle allocates RAM for the table. |
| G15 | Control slots distinguish polling from prompt order. Timing counts individual pressed directions before displacement cancellation. |
| N05 | Desktop mode preserves raw collision counts and uses a separate effective column conflict for validation and timing. |
| X02 | Added checked score construction and binding lookup. Compatibility methods document and retain panics. |
| N04 | Dispatch supplies player count and next poll, screen, modifier, pause action and escape destination explicitly. |
| N06 | Input decodes modifiers, printable characters, special keys, function digits and unknowns. Rendering keeps ordered scan costs. |
| G18 | Saved turn values travel together. Player record access uses a single checked slot conversion. Live state stays distinct. |
| N13 | Shared level numbering, layout count and player limits. Difficulty zero and two retain the level hen count. |
| G11 | Production stores the accepted name prefix with its length. The oracle keeps the nine-byte CR buffer. |
| P02 | Session samples the name request once and applies key edges in order, continuing after Enter. |
| G22 | Named bonus, grain and egg awards restrict valid digit sums to 19. Invalid public bytes retain wrapping semantics. |
| N23 | Production redraws each changed digit once. The trace alone distinguishes the carry call. |
| P06 | Engine control order supplies persistence names and touch lookup. Parsing requires all five bindings. |
| P07 | Storage centralizes optional UTF-8 reads. Only NotFound is treated as absence. |
| P08 | Score validation derives widths from the destination and compares against an optional previous row. |
| P09 | Parentless save paths return InvalidInput. The temporary file remains adjacent to the destination. |
| N24 | Pending score entry uses an optional zero-based row. Initial rankings, rank display and vertical positions share named definitions. |
| N22 | Bonus and timer cadence explicitly distinguish zero, five and other digits. Completion writes live in GameState. |
| X01 | Verified all 256 direction scan costs against the previous leading-zero formula. |
| G09 | Mode 2 owns a fixed command buffer, cursor, ink and named inclusive window. Echo restores the cursor without charging presentation. |
| G10 | Dynamic captions carry row coordinates or palette bytes. Static slices and little-endian values stream directly without a scratch template. |
| N07 | Named display initialization, window reset, clear and bell commands. Palette entries retain reverse order. |
| G19 | Named sprite ranges, explicit pose mappings and a single asset lookup isolate one-based sprite codes. Terrain code three remains shared. |
| N08 | Mode 2 calculates inverted packed positions and clipped XOR destinations. Clipped set pixels still incur the original timing charge. |
| N09 | Lift spawn and movement share the draw path. Sprite rasterization takes an explicit colour snapshot. |
| N18 | Timed board access is independent of actor updates. Reads and writes reuse the calculated index and preserve row-first bounds and page costs. |
| N10 | Level construction runs named platform, ladder, item and actor passes. Last-item charges use slice lengths before narrowing. |
| N11 | Timer initialization belongs to level setup for both play and demo. HUD receives the original difficulty cost. |
| N12 | HUD geometry centralizes panel, score, life and counter origins. Production derives score position and iterates the six visible digits. |
| G17 | Player motion has a dedicated state owner. Each axis advances pixel, tile and remainder together and returns its crossing cost. Test byte access remains available. |
| N14 | Shared tile and wrap thresholds drive side probing and timing. Walk and climb use the same vertical ladder offsets. |
| N15 | Named landing contexts, foot offset, ceiling and lift width. Lift comparisons retain the equality case before descent. |
| N16 | Lift displacement reinterprets signed bits and bounded speeds convert explicitly. Out-of-domain wrapped offsets still behave identically. |
| N19 | Lift progression reports wrap before reset. Duck steering has named speed and bounce limits and remains separate from scheduled clock updates. |
| N20 | Direction selection returns the updated hen once. Eating probes reuse one snapshot and peck phases are exhaustive. |
| N21 | Hen and duck contacts have separate timed checks and named limits. Every hen is visited even after a hit. |
| G08 | Gameplay constructs notes by queue policy and voice. Command bytes and the public Note layout are unchanged. |
| N25 | Pure sound functions own pickup and bonus notes and the movement pitch curve. Silent paths still return before submission. |
| M01 | Three envelopes are decoded at compile time. Voice selection distinguishes inactive, selected silent and death-note latency. |
| M02 | A single 256-entry pitch lookup returns the native divider width. Loader adjustment and noise remain separate. |
| M03 | Chip exposes read-only register queries and command encoders. Scheduled writes retain separate latch and continuation timestamps. |
| M05 | Shared chip, service, loader field and browser rates derive playback limits and callback sizes while preserving distinct residuals. |
| M04 | Notes own nominal service count and flush discount. Simulation launch overhead stays separate from playback. |
| M06 | An optional loader position retires on skip or exhaustion. Bounds are checked before narrowing. |
| M07 | A compile-time 26-byte register capture decodes into thirteen stack words with explicit destinations. |
| M08 | Loader segments group end, IRQ, pitch and noise events. A peekable stream consumes exact-clock writes. |
| P01 | Intro reports redraw and completion independently. Escape selects the last real field and does not also accept Space. |
| P03 | Due-step processing snapshots the pre-step playback state and one post-step delay, preserving unlimited catch-up and both clocks. |
| M10 | Glyph and transition neighbours explicitly handle missing predecessors, retaining distinct zero and space padding. |
| M11 | First-visible-field rules and header rendering are separate from text iteration. Mixed dots still combine foreground and background. |
| M12 | Boot and screen-mode transition share the final command. Each transitional row carries its columns and padding. |
| M13 | Logo rings carry their closing endpoint. Each ray carries its reveal field and first-field clip, including both field 593 rays. |
| M14 | Text reveal and erase fill row slices. Palette expansion is separate from scene composition. |
| P04 | Display geometry derives full and compact output from shared Mode 2 dimensions. Native, portable and KMS sizing use the same contract. |
| M09 | Display validates geometry before chunking and shares logical row and column arithmetic across both outputs. |
| P14 | Display binds compact repaint source, client width and dirty mask together. GDI consumes contiguous runs including bit 31. |
| P05 | Shared completion delivery preserves key-before-score ordering and host error policy. Portable presentation still follows the poll wait. |
| P12 | Closed title and directory-variable choices resolve to wide literals at Win32 calls. Only the test adapter accepts the existing test title. |
| P10 | Wide paths use a checked terminated prefix and a private path constructor. Unicode and absolute path acceptance are unchanged. |
| P11 | Successful file opens immediately acquire ownership. Read failures close via Drop and the writer checks a consuming close before replacement. |
| P13 | Native keyboard scan capacity and mask share the extended width. System F4 handling and pre-pump edge snapshots are unchanged. |
| P15 | WASAPI initialization returns a validated format pairing rate, channel count and renderer. Mix allocation is freed before checking initialization. |
| P16 | Shared owns startup notification, stopped publication and the startup wait. Release/acquire ordering, timeout and join remain in place. |
| X03 | Retained the worker lock. Releasing before mixer updates allows a concurrent submitter to complete and advance its next poll earlier. No equivalent scheduling guarantee exists. Native regressions rerun with the original synchronization. |
| P17 | Browser persistence names both storage slots and the transfer capacity. The hosted and offline builds pass the browser replay. |
| P18 | All eight browser entry points declare the C ABI. Release Wasm export kinds and function signatures match the baseline. |
| P19 | Console and browser share rising-edge state. Platform-specific clearing and extended scan decoding remain local. |
| G02 | Follow-up — Moved oracle execution, register effects, fixture comparisons and scheduler reconstruction into a test-only module. The native scheduler no longer takes a selector. |
| G03 | Follow-up — Production stores a single optional operation and destination pair. Only the reference adapter reconstructs the two pieces independently. Completion consumes the pair once. |
| G21 | Follow-up — Raw control bits and tick counters are private. Only comparison code has direct byte access. |
| N01 | Follow-up — One source signature per traced routine. The test-only adapter scopes nested return sites and static addresses. Production expands to direct calls. |
| N26 | Follow-up — Named timing functions cover rotation outcomes, death and level exits, direction filtering, lift contact and ladder retries. No charge moves across a trace. |
| G17 | Follow-up — Motion initialization and per-axis advancement now belong to PlayerMotion. The draw between spawn position and tile initialization stays in place. |
| G19 | Follow-up — SpriteId now travels through pose, board, HUD, title, tile and character drawing. Only trace snapshots convert back to bytes. |
| G04 | Follow-up — Menu storage converts only in the comparison configuration. Release scheduling stores the typed destination directly. |
| M13 | Follow-up — Named the ray schedule record and separated its reveal and geometry fields. |
| N01 | Follow-up — Dynamic probe, menu, lift, palette and draw sites live in the test-only address map. Conditional addresses are selected by gameplay outcomes. |
| N09 | Follow-up — Removed the implicit-colour wrapper. Every sprite caller now supplies the ink to the XOR operation. |
| M03 | Follow-up — Service latency cases are named separately from register-write spacing. The recent-pitch window remains strictly below 50,000 clocks. |
| N16 | Follow-up — Duck acceleration widens before checking the speed range. Only the unrepresentable negative extreme retains wrapping negation. |
| P07 | Follow-up — Restricted test filesystem imports to the hosts that compile the restart tests. |
| N05 | Follow-up — Removed a redundant conditional compilation block around the desktop comparison write. |
| Formatting | Applied rustfmt to touched Rust files and reran the regression suite. |

## Verification results

### Exact comparison with the baseline

Two temporary source copies used the same additional recording routines. The original came from a Git archive of `c9f9d87`. The second used the final refactored sources. Neither recording routine was added to the repository. Both replayed the key sequence from `tests/production_route.rs` using `tests/fixtures/route.bin`. The comparison read both output streams in full without tolerances.

| Evidence | Result |
|---|---|
| Game comparison build | All 11,862 step exits matched. The 778,734,197-byte stream included each complete 64 KiB comparison image, phase, cycles, step duration, tick, registers, flags, stack pointer, continuations and ordered sound events. This covers screen bytes, RNG, player records and comparison scratch space. |
| Production route | The existing integration fingerprint remained `0x8160b4fcd7bc4a34` after 11,862 steps and 6,107 sound events. The separate last-life case set lives to one at tick 4,600 and subsequently reached name entry. |
| Audio | All 18,244,848 little-endian f32 samples at 48 kHz matched. All 26,335 register writes matched in both clock and byte value. The audio probe scheduled every route event from the accumulated step time. |
| Native and browser replay | The original and final native `web_reference` files matched exactly. `node tools/test-web.mjs` verified 1,193 loader fields, 572,160 source samples, 24 presented frames and 576,000 game audio samples. The test also compared hosted and offline Wasm. |
| Browser ABI | Compared release Wasm type, import, function and export sections to resolve each exported signature. Memory and all eight functions matched. Booleans, indices and pointers remain i32. |
| Test integrity | No changes under `tests/`. All 52 original inline Rust test functions matched their original text after line ending normalization. |

### Platform checks

| Configuration | Final result |
|---|---|
| Windows portable | 47 passed, 3 ignored in both optimized test and release profiles |
| Windows native, `--no-default-features` | 46 passed, 3 ignored in both profiles, including native file, audio buffer and window tests |
| Linux portable under Ubuntu WSL | 43 passed, 3 ignored |
| Linux console under Ubuntu WSL, `--no-default-features --features console` | 45 passed, 3 ignored, including medium-raw input and pitched scanout |
| WebAssembly | Release build and browser replay passed |
| Formatting | `cargo fmt --all -- --check` and `git diff --check` passed |

Default Clippy with `--no-deps -- -D warnings` passed on both Windows configurations and Wasm. Linux Clippy completed with warnings. The strict Linux check stopped at the retained cross-target guard in `build.rs:39` (RP01). The console check also reported four constant-size chunk suggestions in `src/console/kms.rs:191–203` and an owned path comparison in `src/console/terminal.rs:106`. All six diagnostics also occurred on the baseline. No lint was suppressed.

### Post-refactoring macOS verification

[GitHub Actions run 52139187977](https://github.com/NeedsCoffee/RustyEgg/actions/runs/52139187977) checked out `a3d726d9233c338265984e15514c37b8da4c0dd1` on an Apple Silicon macOS 15 runner with SDK 15.5 and Clippy 0.1.101. Intel was cross-compiled. Both desktop checks used the original pedantic and nursery command above. All 261 diagnostic locations and messages matched across architectures. Each target produced 15 more warnings than the original audit, with 22 more library warnings and seven fewer binary warnings. Of the 261 warnings, 101 suggested `const fn`.

| Target | Build script | Library | Desktop binary | Total warnings | Default Clippy | Strict Clippy |
|---|---:|---:|---:|---:|---|---|
| `x86_64-apple-darwin` | 9 | 169 | 83 | 261 | Completed with one warning | Failed at `build.rs:39` |
| `aarch64-apple-darwin` | 9 | 169 | 83 | 261 | Completed with one warning | Failed at `build.rs:39` |

The first job failed during the additional strict Intel check. [Comparison run 52139365450](https://github.com/NeedsCoffee/RustyEgg/actions/runs/52139365450) ran `cargo +stable clippy --locked --target <target> --no-deps --message-format short` with and without `-- -D warnings` for both targets on both `c9f9d87` and `a3d726d`. Every strict invocation stopped at the same pre-existing needless return in `build.rs:39` (RP01), so the comparison job also failed. The guard prevents a Windows host from embedding Windows resources for other targets. No lint was suppressed.

### Limits and retained behaviour

- **X03** remains unchanged in `src/native/sound.rs`. Moving command application outside the mutex creates an interval during which a producer can finish submitting while the worker is still applying the previous batch. That can advance the producer's next poll. The deterministic mixer tests do not establish equivalence for concurrent arrival times, so the existing lock interval remains authoritative.
- The final Linux checks used WSL with the compiler cache wrapper disabled. They did not drive a physical KMS display or switch a live virtual terminal.
- Results establish equality for the exercised inputs. They do not cover every possible input history, real-time device jitter or all thread interleavings. No performance claim is made.

## Clippy remediation after 62d386d

Each increment below passed `cargo test --locked` on Windows with test optimization level 2.

- Apply explicit production imports, const accessors and must-use annotations. Preserve separate audio rounding.
- Guard icon embedding by Windows host and target. Check bounded logo projections with num-traits while keeping the original rounding steps.
- Make chip byte selection, sample conversions and loader timestamps explicit. Keep 64-bit filter arithmetic and the original output precision.
- Use checked loader raster coordinates, name glyph coverage and retain the boot-field fallback. Check desktop elapsed time conversions.
- Pass small copyable game values by value, check bounded duck velocity and group tile crossing constants.
- Share the layout count between storage and level selection. Bound menu, HUD, score and pickup indices.
- Preserve low-word timing at each original narrowing point, after rounding and minimum delays.
- Separate level digits and timer rendering from player panel drawing without changing cycle or trace order.
- Extract blocking name, audio and delay handling and factor native phase costs. Keep all phase matches exhaustive.
- Copy the projection epsilon sign exactly, name the raster column and fixed-size storage types, and clarify label, pose and sound branches.
- Group pending save notifications and distinguish alive and dead states. Preserve the comparison engine's death counter.
- Make value conversions, RNG access, sprite selection and state updates const-capable. Separate runtime hen decoding and facing comparison from direct field reads.
- Share the phase call cost and continuation trace across movement, pause and ranking. Keep envelope tracing test-only and make pure motion updates const.
- Move interpreter returns and stack unwinding into the comparison adapter. Use typed pending requests and shared prompt and menu updates in production.
- Dispatch initial key selection directly and isolate the clock and envelope comparison hooks from native phase timing.
- Check GDI dimensions and header sizes, make Win32 pointers explicit and preserve signed band and DPI calculations.
- Keep the clock trace ahead of the original 50-cycle transition and retain the returned continuation. Consolidate comparison bookkeeping.
- Remove the unused frame-module phase import after moving the clock transition.

### Clippy verification

[GitHub Actions run 52180573896](https://github.com/NeedsCoffee/RustyEgg/actions/runs/52180573896) checked source snapshot `54123f322a60c15a25abb5ec2e986688274aba4f` against the same Clippy 0.1.101 toolchain, macOS 15.8.3 and SDK 15.5 used for the previous checks. The temporary workflow ran on Apple Silicon, cross-checking Intel. It did not execute macOS gameplay. The checked tree matches the working source, manifests and lockfile. Only this report differs. The temporary branch was removed after verification.

| Target | Prior build script / library / binary | New build script / library / binary | Strict default |
|---|---:|---:|---|
| Intel `x86_64-apple-darwin` | 9 / 169 / 83 | 0 / 0 / 0 | Passed |
| Apple Silicon `aarch64-apple-darwin` | 9 / 169 / 83 | 0 / 0 / 0 | Passed |

Each target passed both commands. The original 261 warnings occurred on each target. The strict failure was one of those warnings.

```sh
cargo +stable clippy --locked --target "$target" --message-format short -- -W clippy::pedantic -W clippy::nursery -D warnings
cargo +stable clippy --locked --target "$target" --no-deps -- -D warnings
```

The icon resource step now runs only when both host and target are Windows. This resolves the redundant return without losing the cross-compilation guard. The existing locked `num-traits` package became a direct build and runtime dependency for numeric conversions. No version changed. The filter still rounds the product before addition. No lint was suppressed, no test assertion was relaxed and no reference data was regenerated in source control.

### Regression evidence for the Clippy changes

- All 18 increments passed the Windows portable regression suite, each with 47 passed and three ignored. Windows native passed 46 with three ignored. Windows portable and Linux portable passed Clippy with pedantic and nursery enabled and warnings denied. Windows native and WebAssembly passed strict default Clippy.
- A separate comparison against `62d386d` in temporary copies matched 778,734,197 bytes of game state and trace data across 11,862 steps, plus 18,244,848 individual 48 kHz floating-point samples and 26,335 timestamped sound chip writes, byte for byte. The production route independently retained the expected fingerprint `0x8160b4fcd7bc4a34` over the screen, timing and 6,107 sound events.
- Windows portable release tests passed 47. Ubuntu under WSL passed 43 portable and 45 console tests. Each suite ignored three tests. The console was regression-tested separately from the desktop lint targets.
- The rebuilt native browser reference matched the existing 33,761,280-byte file. Hosted and offline Wasm matched. The loader matched all 1,193 fields and 572,160 source samples. Browser gameplay matched all 24 captured frames and 576,000 audio samples.
- Formatting and whitespace checks passed. Tests establish parity for the exercised routes and recordings. They do not cover every possible input sequence, physical device timing or concurrent audio scheduling.
