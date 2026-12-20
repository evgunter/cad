# Fix list: the form's remainder bound (PR 9657), after its review

You are the implementer of PR 9657 (`boxfinish/form-remainder-bound`). The review read frozen head `902b6f8efb` and is APPROVE-WITH-FIXES, with no MAJOR. The invariant is sound as built: no counterexample by inspection, by 3.3M form-level member checks, or by an exact rational check of the rounding. This is the ONE list to act on; it is the orchestrator's adjudication. `docs/prompts/implementer-discipline.md` still binds you.

**First**, merge main into your branch. It adds a new consumer of the first-order enclosure (`read::bracket` / `door_bracket`, used by `injective.rs` and `clearance.rs`), and PR 9660's restatements. Then merge `boxfinish/review-form-remainder-bound` @ `269d115a46`. It adds `sym::read::review_rows::review_every_nodes_form_encloses_its_members` (`read_review_rows.rs`), which is green on the head and red under re-centring on `v.lo` and under `Σ|k|` dropped. Keep it.

## Must-fix

1. **Some reads go from settled to unsettled. Keep the meet of the two remainder bands instead of choosing one.**
   - DEMONSTRATED: an on/off differential in one binary over random graphs (review_rows' generator, seed `0x1234`, effort 100, thresholds placed in the gap between the two root enclosures) gave 268,758 asks: 15 gained, 14 LOST, 0 sign conflicts. Root enclosures: 151 narrower, 20 strictly wider. One reproducer: graph g901, h in [−1.623, −0.623], margin root − (−2.0119). It reads Positive without the change and Indeterminate [−0.147, 3.012] with it.
   - The body says "the invariant only shrinks remainders, so … never settled → unsettled". That is false, and the body also says the opposite ("not monotone in containment").
   - Decision: both `c ± r` and `mid(v) ± alt` are sound bands for the same remainder (both forms share the `k`s), so their meet is sound, and it is never wider than either. Keep the meet, re-centred on the meet's midpoint, with its radius read outward. The reviewer's probe of the meet lost 0 of the same asks and gained 13. It passes your new row, topo's closing row and the review row.
   - Add the g901 reproducer as a deterministic row: it reads Positive.
   - Re-run the differential (meet against the change switched off) and give its counts in the body.
   - State in the body and in `Affine`'s doc only what is shown: the node's remainder never exceeds either band. Do not claim that downstream enclosures never widen unless you prove it; the measured count is what you can state.
2. **Rows that see the soundness half.** The new row and both closing rows see only "the form does not learn". The mutants that make the form unsound are seen only by seed-drawn fuzz rows that predate the PR, and one is seen by no deterministic row:
   - `Σ|k|` dropped (the new row and topo's closing row stay GREEN);
   - re-centred on `v.lo` (the new row and both closing rows stay GREEN);
   - `mid` rounded inward (NO deterministic row sees it; the fuzz row is red on 2 of 6 seeds).

   Add deterministic rows, with values picked so each mutant reds, and above all `mid` rounded inward: a centre whose two differences round to opposite sides. Re-run the mutant table on your final head (revert, `alt < r` inverted, `v` as the form's range, `Σ|k|` dropped, re-centred on `v.lo`, `mid` rounded inward, and the meet replaced by either single band), and put it in the body.

## Fixes

3. **Docs** (`crates/geom-core/src/sym/read.rs`).
   - `make`'s doc (~479-484) still describes the old function. Say what it returns now.
   - "where that is the tighter" (~508) reads as a tighter enclosure, when only the remainder is smaller.
   - "never exceeds" (~392) has an unstated exception behind `vm.is_finite()`: where the form's range overflows and `nat` is not certified, `mid(v)` is NaN and the old form is kept. Name it, and add a row that reaches the guard (no panic, the old form kept).
   - The sqrt arm's `a.c > 0.0` beside `a.v.lo() > 0.0` (~740): a re-centred `c` lies in `v`, so the conjunct now decides only for forms that were not re-centred. One line saying so.
4. **Tracker.**
   - Drop `work/green/main-red-a-ray-beside-a-moving-silhouette-edge-is-set-aside-at-the-advance-not-the-edge.md`. It is green on main (PR 9660's slow set logs it PASS, and the reviewer's local merge passes it on and off).
   - The census GREEN row (438/183) is behind main: the merged tree reads `topo/src/injective.rs` 446/183, and `geom-core/src/sym.rs` (2, 0) is unlisted. Main's "drifts in seven files" row is "the census as it stands". Fold yours into it, or withdraw it; do not file a fourth count of one family.
   - Re-take `sym/read.rs`'s roster line on the real merge.
   - Correct the "Pins that moved" section and every "gate ok red on main's two" after the merge.
5. **Style.**
   - The test docs in topo `side_reader_boxed_brick_rows.rs` ~598-601 and sweep `an_aimed_ray_over_boxed_door_bodies.rs` ~429-431 name `sym::read`'s private `make` as their red condition. Say the behaviour instead (the form's remainder not bounded by its range), so a rename does not leave them wrong.
   - `.config/nextest.toml:398` keeps "0.32 s (local)" from when the row read two aims. Re-time it.
6. **Cost.** Re-take the four drives with the meet, the same way as before (both arms, one binary, alternating), and give the ratios.

## Report

Send the orchestrator:
- the head;
- the hosted run (on the merged head, so it covers main's new consumer);
- the differential's counts;
- the mutant table;
- one line per item: DONE, PARTLY (and why), or DECLINED (and why).

Then hold for the delta read.
