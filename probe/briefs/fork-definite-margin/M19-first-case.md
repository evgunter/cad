M19, the decisive case first (probe lane; the rest of M19 follows). Tree `boxfinish/probe-switch-off` with today's main merged, box arm off. Measured.

THE DOCUMENT (verb-built, driven; a probe row `m19_tilted_cut` in editor-core's tests): a unit-square prism of height 1; a tool prism of height 3 over the polygon (−1, lift), (2, 0.9), (2, 3), (−1, 3), slid by −1 in z (no coplanar caps); `Subtract { from: stock, tool }`. So the cut wall is a slanted plane through kernel verbs only, pivoting on the variable `lift` = 0.5 ± half. (I could not express M16b's rotated brick as nodes; the slant is in the tool's profile. The node kinds have no free rotation short of a mate; say if you want that tried.) Driven by `drive` with `max_leaves: 64`. Form reading ON = `BOXFINISH_M16_ON=7`: the shipped atoms plus trig, Select and hull, frozen nodes closed, depth 8, answering where today is undecided.

OFF AGAINST ON:
 half | OFF certified / refused / splits | ON certified / refused / splits
 0.05 | 16 / 0 / 15 (4.9 s) | 0 / 4 FlipCrossing / 3 (1.7 s)
 0.1 | 32 / 0 / 31 (9.5 s) | 0 / 8 FlipCrossing / 7 (3.1 s)
 0.2 | 53 / 11 Budget / 63 (18.4 s) | 5 / 13 FlipCrossing / 17 (7.0 s)
 0.4 | 0 / 64 Budget / 63 (13.5 s) | 42 / 13 FlipCrossing + 9 Budget / 63 (22.6 s)
 With a leaf budget of 1, the root is refused `Budget` both ways at all four widths.

SO, BOTH DIRECTIONS HAPPEN:
1. With the reading OFF the document over ±0.05 CERTIFIES WHOLE (16 leaves of width 0.00625). With it ON, the same box is REFUSED: four leaves of width 0.025, each `FlipCrossing` with EMPTY flip evidence. A certified box turns.
 Why, by the row-level diff of the leaf's decision log against the witness's (a probe print in `classify_replay`): same 6 rows; the first differing row is the Subtract node, 4,319 verdicts in the witness against 4,346 in the leaf; they agree for 4,291 verdicts and then the witness reads `side_at_infinity_advance` where the leaf reads `side_at_infinity_denom`. No verdict of the common prefix has a different sign, and none of the asks the reading decided has an f64 member disagreeing (sampled). The leaf's side reader reads the body's orientation by a different ray sequence than the witness's: with the reading OFF an earlier undecided ask makes the leaf Bisect before its log is ever compared; with it ON those asks are answered, the side reader's remaining undecided rays are set aside (tolerated), the leaf completes, and its log is then a different log. `classify_replay` calls any vector difference `FlipCrossing`, which is terminal, so the box is refused where further bisection (what OFF does) certifies it. The same result with the reading's answers marked proven or not.
2. Where OFF runs out of budget, ON certifies: at ±0.4, OFF 0 certified (64 leaves stopped at the budget), ON 42 certified leaves spanning lift offsets −0.4 … 0.35 (widths 0.003 … 0.025); at ±0.2 ON certifies 5 leaves over 0.125 … 0.2. These are the leaves the sharpening asks for (stopped at the budget OFF, certified ON, verb-built, driven).
 THE CHECK E6's SENTENCE IS ABOUT, on those: each ON-certified leaf's document replayed at f64 at its two corners and five interior members, the certifying verdict vector compared with the witness's: 47 leaves × 7 members = 329 builds (plus the nominal each width), ALL EQUAL the witness's vector, none differs, no node fails. (For reference the OFF-certified leaves: 707 member builds, all equal.)

NOT YET: which asks decided the newly certified leaves at the least band and their sizes (your count 3); E12's `slab(1.0, half)` (I believe it is the `slab(half, taken)` row of `a_taken_slab_over_a_box_is_never_refused_as_a_flip.rs`; it will be in the corpus pass); the tour's drives and the corpus off against on. Continuing.
