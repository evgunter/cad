# at-rest-table-reach: fix pass 7 (PR 9314, from 506a37eebc)

Delta review 7 (session_01BJC3B1goAaHWb8WE37Ru7y) found it NOT MERGEABLE, with 1 MAJOR. Fix 6's closures hold: D6-P1, D6-P3 and D6-P4 pass. Every cover grant reads `stretch(ends)`. The union has no epsilon, and lo is the outer near distance.

Probes are on `heldrecords/review-at-rest-shared-run-d7-probes` (ac58e69ea8). It is the head with d6-probes merged, and the d3–d6 probes ported to ends. Port D7-P1 as a pin.

**This is the fifth instance of one root, so this pass closes the CLASS, not the instance.** The fix-6 rule stands: every test that grants cover, or removes or skips a boundary (from cover or from lo), reads an inner bound. Tests that can only refuse or widen may read the outer box.

1. **MAJOR-1: seam_sides matches on the boxes' along extent** (:690-699). A matched pair is `continue`d before near() (:339), so a real boundary leaves lo (D7-P1: the head reads (0.5, 0.5) where the truth is 0.1).
   - **Ruling:** a seam match is a grant. Match on the overlap of the two steps' `stretch(ends)`, never their boxes.
   - Drop from lo and cover only the matched overlap. Each step's part outside the overlap keeps its near distance in lo and grants no cover. If splitting a step's lo contribution is not clean, the safe alternative is that a partly-overlapping pair is not matched at all (near_only, which only refuses). Say which you chose.
   - Run seam matching after the locality skip, or show that a far-off partner can no longer drop a near step (S7).
2. **The class audit (S5).** Enumerate in the PR body, as a table, EVERY site that reads `ChartStep::along`, `ChartPiece::along` or any other outer box to skip a boundary, remove it, or grant cover. The reviewer names at_an_end, off_the_runs, seam_sides, crossing's at_an_end(piece.along) (:762-769) and the locus-outside-hull (0,0) at :367. For each, give:
   - what it grants or removes;
   - the bound it reads (inner or outer);
   - why that is sound, or the fix.
   An outer bound is sound only where using it can only refuse or widen. The reviewer argues at_an_end's skip, far_off and the (0,0) grant are sound on the outer box; confirm or fix each, and state each argument at its site in one line. A site you cannot argue sound gets the inner bound.
3. **S6:** state on `ChartBoundary::locus_runs` (and assert in debug, if cheap) that along does not wrap wherever runs are non-empty, since off_the_runs depends on it.
4. **S3:** "inner bracket" (a numeric interval's inward end) and "inner bound" (where the curve provably stands) collide, and that collision is MAJOR-1's root. Rename so that each word means one thing across the module; for example, the "inward end" of a bracket against an "inner/outer" bound of a curve.
5. **S4:** one end-assembly rule. The tests' nurbs_step, chart_step and topo's sheet `step` should build ends through the one function cover.rs uses, or at least the same helper with the forward flip.
6. **S2:** the new pin `a_box_covers_only_between_its_curves_ends` has a `Straddles | InBand => {}` arm that cannot go red. Assert the reading it gets, Arm today.
7. **S1:** rewrite the PR body (fix6 item 5 is still undone).
   - Drop "after the fourth delta review", "at its own copy nearest", "an upper bound by construction", "never the touch's Zero" and the old pin name.
   - Add the inner/outer rule, the class table (item 2), the pins with ChartPiece in the export list, and the numbers for rounds 14, 15 and 16.
8. **Rounding notes:** the f64 ends overreaching by an ulp, and the last piece's at(16). Bracket the ends inward where it is cheap, or argue at the site why an ulp of overreach cannot reach a real gap. Rings (D7-P2) only refuse, so they can stay as they are; give one line at covers().
9. **Evidence:** report round 15 (506a37eebc) when it lands. The reviewer expects more refusals where two steps' ends miss each other by a rounding width, so look for built→refused by name there. Then run round 16 at the fix-7 head, slow set, both ε, against the merge base, and stop on any built→refused.
   - If rounding at shared vertices costs real builds, the sound fix is to read the joint from the shared vertex (topology), not to put an epsilon in the union.

S8 and S9 (making the on-locus test a Sides method; shared_run.rs at 2k lines) are optional this pass. If you split the file, move only the tests.

New commits only. Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
