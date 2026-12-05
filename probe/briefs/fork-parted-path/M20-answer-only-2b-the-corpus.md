ANSWER-ONLY, result 2b and the count for PR 7700 (probe lane). Tree `boxfinish/probe-switch-off` at d9ed5c7ecc. No job is running. Measured unless marked.

THE CORPUS, READING OFF (`editor-core`, 312 drives, record diff on)
- EVERY leaf has the class it has today: 32,914 of 32,914 boxes replayed in both runs the same; 32,933 leaves replayed both ways. Final: certified 694 (235.7125), named flip 411 (14.8149), budget by depth 49 (18.0469), by leaves 15,432 (36.2817), sliver 489, reads-no-variable 5: each count and volume identical to today's. Splits therefore identical.
- No leaf newly certifies, so no new member replay; the 694 certified leaves' members are 4,144 of 4,144 equal. Today's certified leaves that hold a dropped F23 / F31 / F41 outcome (100) all certify as the same leaf.
- Leaf time 522 s (11-29) → 558 s, with the same caveat as the tour: this run also writes the record diff and is six days later; not a clean cost figure.
- Tests: the usual 30 failures plus one, `edit_refusal_recourse::every_predicate_a_subtract_logs_has_words_or_a_reason`, which (inferred from its name, not read) counts the predicates a subtract logs: the casts' steps are no longer among them. No drive runs away; the watchdog stopped nothing.

(3) WHAT STILL DIFFERS ON A NODE'S RECORD ONCE THE CAST STEPS ARE GONE
- Corpus: 630 record-diff lines, and every one is the SAME predicate at the same step with its sign turned: `segment_gap` 300, `path_junction_turn` 210, `extrusion_normal_component` 120. None is a different predicate at a step, none a longer or shorter record, none a cast's predicate (`bool_point_in_solid_*`, `side_at_infinity_*`). These are the named flips (411 final flip leaves, and the flip leaves replayed above them).
- Tour: 0 diff lines. Tilted cut: 0 diff lines, reading on and off.
- So nothing of the "another ray after a graze" kind remains: with the casts in their own frame the only way a decided leaf's record differs from the witness's, in these populations, is a turned decision.

THE COUNT FOR PR 7700: under answer-only, does any decided leaf still part from the witness's record with no turned decision?
- NONE, in any population measured: tilted cut reading ON 0 (today 41 at these six widths), tilted cut OFF 0, tour OFF 0, corpus OFF 0.
- Not run under answer-only: the tour and the corpus with the reading ON. Today those show 0 parted (M20), so the cut ON was the only population with any; say if you want the two ON passes for completeness (about 30 min).

SUMMARY OF ALL THREE RESULTS: answer-only changes the tilted cut alone. Reading ON it certifies widths 0.025 and 0.05 whole with no split and 5.9570 of 6 overall with no flip (today 1.7148 with 41 parted leaves); reading OFF it certifies one width earlier (5.75 of 6 against 4.8281), because the dropped frame also takes the escalations of casts that were set aside or superseded. Tour and corpus: not one leaf changes class. Member replays equal everywhere (cut 300 of 300 ON and 590 of 590 OFF, tour 2,343, corpus 4,144).

CAVEATS: 28 + 58 of the corpus's diff lines carry the label of a leaf that certified or bisected; the diff line is written inside the comparison, so those labels are stale (a comparison run outside a labelled leaf, e.g. by a test calling the classifier directly); I classified the lines by their content, not their label. The probe's switch is in `side_reader::side_at_infinity` only, so the three other callers of it (`props.rs`, `solid_contain.rs`, the reader's own tests) are under the switch too, by construction. I will add these results to `probe/` as `M20-ANSWER-ONLY.md` on `boxfinish/probe-side-reading` and push; nothing else is queued.
