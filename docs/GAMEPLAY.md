# Gameplay and update order

The [dispatcher](../src/game/native.rs) matches one phase at a time. The
following diagram collapses keyboard, delay and sound continuations.
A return to the host can happen inside any of these sequences.

```mermaid
stateDiagram-v2
    [*] --> Attract: Boot and defaults
    Attract --> Bindings: K
    Bindings --> Attract: Five accepted keys
    Attract --> Players: S
    Players --> Attract: Timeout
    Players --> Ready: 1 to 4
    Ready --> Spawn
    Spawn --> Input
    Input --> Paused: H
    Paused --> Input: Bound key
    Paused --> Attract: Abort after frame checks
    Input --> Input: Normal update
    Input --> Death: Fatal update
    Input --> Bonus: Last egg and alive
    Bonus --> Spawn: Next level
    Death --> Rotate: Lives remain
    Death --> Ranking: Last life
    Ranking --> Rotate: Another player remains
    Ranking --> Attract: No players remain
    Rotate --> Ready
```

## Menus and setup

[Menus](../src/game/native/menu.rs) alternate rankings and controls with
demonstration layouts. A demo shares spawning but returns to the menu.
Start is checked before redefine. Numeric selection scans 1 through 4
in order and times out after 25,600 unsuccessful passes. The delay loop
counts 65,536 iterations with a slower step each 256th iteration. Its
closed-form calculation must include the last completed iteration even
if it crosses the frame budget.

[Bindings](../src/game/native/controls.rs) prompt for up, down, left,
right and jump. Polling uses right, left, down, up and jump. Shift and
Control are checked separately. Duplicates and H are reserved. Desktop
mode permits row and column combinations rejected by the BBC matrix.

[Round setup](../src/game/native/round.rs) starts all four records with
five lives, zero score and level index zero. Only the selected players
take turns. For index L the layout is L modulo 8 and difficulty D is
the integer quotient L / 8. The displayed level adds one with byte wrap.
The new bonus is 100 times the displayed number capped at nine hundreds.
The timer starts at 100 times (9 minus min(8, floor(D / 2))).

[Stage construction](../src/game/native/stages.rs) clears graphics, paints
the HUD, clears the 20 by 25 board, lays platforms before ladders, records
the optional lift, restores uncollected eggs and grain, then seeds hen
positions. The spawn draws lifts, duck and hens before the player. Player
coordinates start at (60, 32), with cell (7, 2) and offsets (7, 0).
Keep these values independent. Recomputing cells by dividing pixels by
eight would change the first movement.

## One live update

1. [The scheduler](../src/game.rs) ages queued tones and samples shortcut
   edges. Shift+F8 selects the next level, Shift+F9 requests a life below
   the byte limit. Assisted players bypass ranking until a new game.
2. Poll H. While paused, scan bindings for a resume or check H with
   Escape to latch abort. Otherwise scan the five controls. Opposite
   directions cancel. Each press still contributes to input timing.
3. [Move](../src/game/native/movement.rs) according to the action, erase
   the old pose, update both axes and redraw. Probe the current column
   and round the row up when the vertical offset reaches four.
4. If an egg is present, decrement the remaining count before requesting
   its sound. Both kinds of item remain on the board until sound admission.
   On resumption record the object, erase it and score. Only then consider
   the [movement cue](../src/game/native/sound.rs), using the old schedule
   parity.
5. [Advance actors](../src/game/native/frame.rs) in order. Move one lift,
   run one bird or clock slot, grant a pending life, check every hen,
   then check the duck. Do not short-circuit the remaining contacts.
6. Read the 100 Hz clock. The initial update uses 10 ms. Subsequent work
   normally targets 30 ms, retaining the sub-interrupt remainder when
   late. Resolve latched death or y below 17 first, then zero eggs, then
   abort, then another input boundary. A fatal last egg takes priority
   over the bonus. A surviving last egg takes priority over abort.

## Motion and contact

Game y increases upwards. The walk step is one horizontal unit and ladder
input is two vertical units. Walking onto a ladder requires horizontal
offset three. A jumping catch checks the projected offset and retains
vertical input separately from the jump speed. Landing tests the swept
tile boundary. A descending overshoot is corrected to the surface.

Walking, climbing and riding can start jumps. Horizontal drift is saved
at takeoff. Vertical speed is 2 minus min(6, floor(age / 4)) before the
age increment. At y of 220 or above the jump turns down. A side impact
can reverse drift. An unsupported walk enters a fall with direction-dependent
age. After incrementing age, a fall retains drift below four, then drops
straight down at up to four units per update.

Lift heights start at 8 and 90. The alternating platform rises by two,
wrapping 224 to 6. A jump checks both heights using the feet 17 units
below the player origin and compensates for the moving platform. A rider
rises by one even on the step that leaves the lift. Riding into the ceiling
is fatal.

[Contact tests](../src/game/native/actors.rs) use signed differences after
byte wrapping. For hens the horizontal interval is −5 through 5. For the
released duck it is −9 through 1. Vertical distances use −14 through 14
after subtracting one from hen y or five from duck y. On underflow
`probe_height` subtracts an extra pixel. Preserve these inclusive bounds.

## Birds and time

[Schedule](../src/game/actors.rs) advances modulo eight before dispatch.
Slot four advances time, zero updates the duck, and the other six rotate
through hen indices. The descending cursor restarts at eight below
difficulty four and five thereafter. Absent slots still cost a turn.
Difficulties zero and two use the layout count, one has no hens, and
three onwards have five. The duck is free from difficulty one.

A hen probes platforms below adjacent columns and ladders below and
above. A forced direction wins. Otherwise discard the reverse route and
intersect choices with successive [random bytes](../src/game/rng.rs)
until one bit remains. Rejected draws affect later decisions. Two
four-unit steps change one cell. Adjacent grain can start a peck instead.
Eating it marks it collected without awarding player points. The duck
accelerates one unit per axis up to speed five, checking wrapped proposed
positions against y below 40 and x at least 144 before moving.

## Score, death and progression

[Scoring](../src/game/ranking.rs) carries right to left across eight
decimal digits. The HUD omits the first two. A change at the ten-thousands
place requests a life. An egg pays 100 times min(10, floor(L / 4) + 1).
Grain pays 50 and sets freeze to 20 **clock slots**, not 20 frames.

[Countdown](../src/game/native/countdown.rs) consumes freeze before time.
Reaching zero records death. Otherwise timer units of zero or five also
reduce outstanding bonus. After the last egg each remaining bonus unit
pays ten points. Apply any life award before the sound on multiples of
five. The host yields after those cues. Increment the level byte, save,
reset pickups and bonus, reload and rebuild without rotating players.

Death saves progress before the death sequence. Only afterwards is a
life deducted. Rotation checks one of four slots per transition, skipping
inactive and eliminated players. The next player's board is rebuilt from
their collected flags. On the last life, [ranking](../src/game/native/scores.rs)
inserts before the first strictly lower score. Ties retain priority.
Name entry suspends until submission. The final retirement returns to
attract mode when no active players remain.
