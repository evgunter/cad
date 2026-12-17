# at-rest-table-reach: fix pass 5 (PR 9314, from 930d888762)

Delta review 5 (session_01BJC3B5hLH962Eodf5tAc8q) found it NOT MERGEABLE, with 1 MAJOR and 1 MINOR. Fix 4's closures of D4-P4 and D4-P3 hold, and so does lo's soundness under copies_within.

The probes are on `heldrecords/review-at-rest-shared-run-d5-probes` (0f8afe7f5). Run them with `REVIEW_ASSERT=1 cargo nextest run -p geom-brep -E 'test(/shared_run::/)'`. Port D5-P1..P3 as pins.

**The root, three reviews running:** a step that does not stand wholly on one side is still entered as standing on both. Fix it at the root, once.

1. **MAJOR-1: a straddling or undecided step covers a side it does not stand on.** The straddle branch pushes `far(x1.max(0), step.along)` and `far((-x0).max(0), step.along)` onto both sides. The on-locus branch with `holds_plus == None` does the same. covers_all then believes a side is bounded.
   - **Ruling: a stretch covers a side only where a box lying wholly on that side stands over it.**
     - A step that straddles, or whose side is undecided, contributes no cover on either side as a whole.
     - Its pieces, read by `crossing` at their copies, cover their own stretch on the side they lie wholly on. Pieces that straddle cover nothing.
     - Every step, and every piece, still contributes its near distance to lo on each side it reaches.
     - hi then takes the cap wherever no wholly-one-sided box covers. That is an upper bound by construction.
   - Pin D5-P1 and D5-P2, plus the on-locus undecided case (write a probe for it).
   - Correct the PR body's "never the touch's Zero" and "by construction", and SideRead's and of_chart's docs (S2, S5), so that they say exactly this rule.
2. **MINOR-1 and S1, S7: one placement for every box round the turn.** Steps, pieces and across_hull all go through the same reader: every copy within the quarter turn, the same way.
   - seam_sides may keep the nearest copy of a point, but it should go through the same helper and say why at the site.
   - Pin D5-P3.
   - **copies_within:** derive the turn range from the box and the locus, not a hand-written ±3. Failing that, fail loud past it.
   - **turn_bracket:** state which end each use takes and why it errs safely, or take the safe end per sign.
3. **S6:** keep one mechanism for "uncovered → cap". If the hi.max(lo) clamp stays, say at the site what it covers that covers_all does not.
4. **S4:** the past-half-a-turn pin's Arm arm should assert far ≥ the true far (the bore's reach), not merely far ≥ near, so that it can go red when hi under-reads.
5. **S3:** the doc width and the stale inline comment.
6. **Evidence:** round 14, slow set, both ε, at the merge base. Covers now shrink, so more poses read the cap and may straddle. Report every built→refused by name with its enclosure, and stop if there is any.

New commits only. Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
