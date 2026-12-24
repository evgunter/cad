---
id: the-bracket-proves-fewer-and-freezes-more-with-the-radius-stored-as-decided
kind: issue
title: The filleted bracket proves 19 fewer theorems and freezes 321 more forms with arcs' radii stored as decided, and the kept-atom ladder recovers none of them
status: closed
opened: 2026-11-28
closed: 2026-12-24
priority: P2
cost: M
---


Found by BOXFINISH's signed-radius unit (PR 7686), re-cutting
`editor-core`'s `Sym<Interval>` pins on its merge of main `bbe2b18f6e`
(2026-11-28), at ε `1e-9` and `1e-6` alike.

`r2_filleted_bracket`, replayed past its ceiling
(`sym11_exact_channel_rows::sym11_the_exact_channel_never_contradicts_past_the_ceiling`),
`symbolic / numeric / frozen`:

| | symbolic | frozen |
|---|---|---|
| main | 1329 | 53 |
| the unit's head | 1310 | 374 |

At its nominal (`sym_9_retry_interval::sym_9_the_kept_atom_ladder_recovers_what_phase_1_measured`)
main reads `[1323, 1544]` and the ladder retries 6 of them
(`[1329, 1538]`); the head reads `[1304, 1565]` and the ladder retries
none. The other four measured documents hold or gain on the head (the
plate `951`, the annulus `511`, the link `801 → 805` with its frozen
count `1493 → 656`, the pad `1455 → 1471` with `127 → 59`).

**The cause, measured.** One switch on the unit's head and nothing
else, `profile/src/path.rs` `fillet_arc` storing `carrier.radius.abs()`
(a reviewer's measurement on `5bbf0a46c9`), `sym11` symbolic / frozen:

| document | head | under the switch | main |
|---|---|---|---|
| bracket | 1310 / 374 | 1323 / 25 | 1329 / 53 |
| pad | 1471 / 59 | 1367 / 55 | 1455 / 127 |
| link | 805 / 656 | 805 / 656 | 785 / 1501 |

Under the switch the ladder retries again on the bracket (1) and
`carrier_matches_mapped_source` reads `[321, 12]` against the head's
`[315, 18]`. So the bracket's loss and the pad's gain are one line: the
fillet's arcs storing their carrier's radius as written. It merges as
a cost of that spelling (ruled at the unit's review): no document
refuses or reads wrong.

**What was switched and found not to be it** (local switches on the
head, none committed): the gap's spelling (`(n − r)·s/s` against the
squares' difference over `s`), the line×circle margin's spelling, and
the fillet offsets' `abs`: the same theorem counts under each.
**Not switched:** `Arc2::register_radials` and main's direction mint.

**Not measured:** which forms freeze, and why a radius spelled `r`
where it was `|r|` costs the bracket theorems while it gains the pad
them.

`sym11`'s floor and frozen ceiling for the bracket are re-cut to the
head's `1310` and `374` with this row named at the pin; its doc says a
form that newly freezes reds there, and this is one.

**The tests that say it is closed.**
- The bracket's `sym11` floor is back at or above `1329` and its
  frozen ceiling at or under `53`, or each lost theorem is shown to be
  a reading no longer taken.
- The ladder row's bracket retries are accounted for.

**Two predicates that carry part of it** (`decide_3_split_rows_interval`,
the rule-G-shut and shipped columns, theorem / numeric):
`carrier_matches_mapped_source` is `[315, 18]` on both sides where main
reads `[327, 6]` and `[323, 10]`; `carrier_on_surface_1` is `[235, 8]`
on both, where this unit read `[242, 1]` and `[241, 2]` before main's
direction mint was under it (main does not pin it). On both the two
columns now agree, so the rule-G-against-H trade the ladder used to
take back is not there to take.

## Measured on `boxfinish/fillet-radials` (2026-12-13, PR 9119)

A note from BOXFINISH, not a close: this row is SYM's. On that branch
the line×line fillet builds its tangent points and records its radials
from its legs' held unit directors (no root, no sign atom), and its
setback is `σ·r·tan(φ/2)` with `σ` the corner's decided turn as a
literal. The bracket's whole-box replay (`sym11`) proves **1399** and
freezes **4** (`numeric` 1557), the same at ε 1e-6, 1e-9 and 1e-12;
main at `0d4a962126` reads 1324 and 376 in the same row. Both closing
tests above read true there: the floor is past 1329 and the ceiling
under 53. The ladder retries nothing on the bracket's leaf at the
drive's default budget or at 64 terms (`sym_9_the_brackets_leaf_needs_no_rung`
pins `[1399, 1557, 0, 4]` and `[1397, 1559, 0, 20]` under every
setting of the ladder). In `decide_3_split_rows_interval` the bracket's
`carrier_matches_mapped_source` reads `[333, 0]` and
`carrier_on_surface_1` `[243, 0]` on both columns.

## Closed (2026-12-24, tracker clean-up): fixed

The line-to-line fillet records its radials from its legs' directors (BOXFINISH, PR 9119). `crates/editor-core/tests/sym11_exact_channel_rows.rs` now pins the bracket at 1,399 symbolic and 4 frozen, past both of the row's targets (1,329 symbolic, 53 frozen on the old main).
