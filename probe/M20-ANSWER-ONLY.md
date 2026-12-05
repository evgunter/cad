# M20 addendum — the "answer only" switch

Tree: `boxfinish/probe-switch-off` at d9ed5c7ecc. `BOXFINISH_M20_ANSWER_ONLY=1`: in `side_reader::side_at_infinity` the casts (`cast_aims`) run in a frame of their own that is dropped; `side_read` is logged once, as today; where no reading answers (a pair in band, or every aim set aside with the fallback refusing) the reading is put on the node's log. Nothing else changes. **Measured** unless marked. "Today" = the same tree without the switch. Tabulator: `probe/m20/cut6.py`, `m20cmp.py`.

## Corrections first

- The dropped frame takes the casts' escalations with it as well as their verdicts, so with the reading OFF the tilted cut certifies one width earlier than today. A node is undecided only where no reading answers at all.
- Leaf times below were taken six days after the "today" runs and with the record diff on; they are not a clean cost of the switch.

## 1. The tilted cut (`m19_tilted_cut`, six half-widths)

| half-width | ON today | ON answer-only | OFF today | OFF answer-only |
|---|---|---|---|---|
| 0.0125 | flip 1 (1.0), 0 splits | certified 1, the root, 0 splits | certified 4, 3 splits | certified 2, 1 split |
| 0.025 | flip 2 (1.0), 1 split | certified 1, the root, 0 splits | certified 8, 7 splits | certified 4, 3 splits |
| 0.05 | flip 4 (1.0) | certified 2 (1.0), 1 split | certified 16 | certified 8 |
| 0.1 | flip 8 (1.0) | certified 4 (1.0), 3 splits | certified 32 | certified 16 |
| 0.2 | certified 5 (0.1875), flip 13 (0.8125) | certified 9 (1.0) | certified 53 (0.8281), budget 11 | certified 40 (1.0) |
| 0.4 | certified 42 (0.5273), flip 13 (0.4062), budget 9 | certified 43 (0.9570), budget 21 (0.0430) | budget 64 (1.0) | certified 48 (0.75), budget 16 |

Certified volume of 6: ON 1.7148 → 5.9570, OFF 4.8281 → 5.75. Flips (no turned decision): ON 41 → 0. Member replays under the switch: ON 300 of 300 equal, OFF 590 of 590 (510 on 102 newly certified boxes). Leaves replayed ON 188 → 156, OFF 370 → 262.

## 2. Tour and corpus, reading OFF

- Tour (4 drives, 1,026 leaves): every leaf keeps its class; 211 / 301 / 511 on the first drive; certified 2.9526 of 4; members 2,343 of 2,343; leaf time 389 → 458 s.
- Corpus (312 drives): 32,914 of 32,914 boxes replayed in both keep their class; every final count and volume identical (certified 694, 235.7125; flip 411; budget 49 + 15,432; sliver 489); members 4,144 of 4,144; leaf time 522 → 558 s. Failing tests: the usual 30 and `edit_refusal_recourse::every_predicate_a_subtract_logs_has_words_or_a_reason`.

## 3. What still differs on a record; parted leaves

- Corpus: 630 record-diff lines, each the same predicate at the same step with its sign turned: `segment_gap` 300, `path_junction_turn` 210, `extrusion_normal_component` 120. No cast predicate, no differing predicate at a step, no longer or shorter record. Tour 0; cut 0, on and off.
- A decided leaf that parts from the witness's record with no turned decision: **none** (cut ON 0, was 41; cut OFF 0; tour OFF 0; corpus OFF 0).

## Not measured

- Tour and corpus with the reading ON under the switch (today they show no parted leaf).
- A same-session timing pair.
- 86 of the corpus's diff lines carry a stale leaf label (a comparison outside a labelled leaf); they were classified by content.
