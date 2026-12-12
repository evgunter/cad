---
id: the-pole-has-two-nearest-half-turns
kind: issue
title: At the least turn's pole the seat turns by a half turn about across(from) and writes Orientation::toward's, two spellings that part on a tie (Rz180 against Rx180)
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Filed by PYDOOR's seat lane (the fix pass on PR 8503), from its review.

**What it does.** At the least turn's pole (the copy's mated direction within the band of the target's reversed) two functions each pick a half turn:

- `turn_onto` (`crates/editor-core/src/mate/turn.rs`) turns the copy by the half turn about `across(from)`, then a second least turn. `seat_after` (`crates/editor-core/src/mate/seat.rs`) stands the copy there and reads its values from there.
- `seated` (same file) writes `Orientation::nearest(at).toward(copy_dir, d)` (`crates/editor-core/src/mate/orient.rs`), the orientation the pole refusal `MateFault::Backwards` names (`value.rs`, `nearest()`).

The two agree when `from` is `±x`: `across` names `y` and `toward`'s tie keeps `y`. They part when `from` is `±y` at the identity:

- `across(±y)` is `z`, so the seat turns by `Rz180`;
- `toward`'s tie keeps the identity's `x`, so it writes `Rx180`.

The chart then reads a spin of a half turn about `d` to carry the written `Rx180` onto where the seat stands. The row `at_the_pole_the_refusals_half_turn_is_written_not_the_seats` (`crates/editor-core/tests/intent_value_chart_orientation.rs`) pins that `Rx180` is written.

**Why it is P3.** The copy lands where the seat stands it and the bundle evaluates. The cost is a half-turn spin value where a zero would do.

**Owed.** `across` is a live caller: the value chart's spin reference (`value.rs`, `Chart`) reads it. So the pole's half turn should be one function. Either the seat turns by the written orientation's half turn (`toward`'s), or `toward`'s tie-break reads `across`.
