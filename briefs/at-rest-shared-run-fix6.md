# at-rest-table-reach: fix pass 6 (PR 9314, from 280418bf52)

Delta review 6 (session_01BJC3B4sJXLneFV8yw4rm1U) found it NOT MERGEABLE, with 1 MAJOR. Fix 5's closures hold: d5 MAJOR-1 and MINOR-1, lo's soundness, and copies_within is complete (checked by brute force).

Probes are on `heldrecords/review-at-rest-shared-run-d6-probes` (1dadbd2c3). That branch is 280418bf52 with the d5 probes merged in, and it drops the duplicate strip_cut. Run them with `REVIEW_ASSERT=1 cargo nextest run -p geom-brep -E 'test(/shared_run::/)'`. Port D6-P1 as a pin, and D6-P3 too once item 2 below has landed.

**This is the same root, now on the other axis.** Fix 5 made "wholly on a side" sound. "Stands over a stretch" still reads the box's along extent, and the box is chart_box, an OUTER bound: the control hull at `pcurve_cache.rs:2034`. Where the curve turns back along the locus, the box claims stretches where no boundary exists (D6-P1).

## The rule, stated once for both axes

Every test that GRANTS cover must use an INNER bound. Every test that can only REFUSE or widen may use an outer bound.
- **"Wholly on side s"** is a test that grants cover. Read it from the outer box; it is already right.
- **"Stands over stretch [a, b]"** must be an inner bound: a stretch the boundary provably crosses. The construction to use: a step is a connected curve, so by the intermediate value theorem its along projection contains every value between its two endpoints' along coordinates. Its stretch is therefore `[min(along(p0), along(p1)), max(...)]`, with the endpoints evaluated exactly or bracketed inward, never the hull's along extent.
  - This applies to a piece the same way: its own endpoints.
  - It applies to the on-locus step's Zero cover the same way.
  - A step that turns back over its own stretch covers less than it reaches, so hi reads the cap there. That is too wide, so it only refuses. That is the accepted cost.
  - lo keeps the outer box, unchanged: the near distance of the hull, at every copy.

Write the invariant once in the SideRead and of_chart docs (:468, :246), in these terms (S2): cover is granted only by inner bounds, and lo reads only outer ones. Where it says this, it replaces the false premise sentence.

1. **MAJOR-1:** as above. Pin D6-P1. Also write a probe of an on-locus NURBS step whose along extent overreaches. If you cannot build one, say so and argue from the code that the endpoint rule covers it.
2. **NOTE D6-P3, seam_sides:** an unmatched seam pair "only reads the run shorter" (:547). That is the gluing direction at hi.
   - Ruling: an unmatched pair grants no cover. Its stretch reads the cap for hi, and its near distance still feeds lo.
   - Fix the doc to match (S3). Pin D6-P3.
3. **S1 / S7, one placement in arithmetic:**
   - The on-locus x0/x1 at copies[0] (:333) and the across_hull loop (:325) should go through the same placement helper as Sides::enter.
   - Better: one Sides method per kind of box, so that "who covers" is one site.
4. **S4 / D6-P4, MOST_COPIES:** a boundary that cannot reach the run's quarter turn along the locus should not refuse the reading.
   - Do the locality test before copies_within, or give the >64 refusal only for boxes within reach.
   - Make the doc at :687 say what is enforced.
   - Pin D6-P4 (that the far-off helix does not refuse), if that is cheap.
5. **S5, the PR body:** rewrite it to describe the code as it now stands. Drop "after the fourth delta review", "at its own copy nearest", "an upper bound by construction" for the farthest reach, and "never the touch's Zero". State the inner/outer rule, list the pins, and give round 14's and round 15's numbers.
6. **S6:** make the past-half-a-turn pin's Straddles/InBand arm assert something, or say at the site why it cannot.
7. **Evidence:** let round 14 (at 280418bf52) finish and report it. Then run round 15 at the fix-6 head, slow set, both ε, against the merge base. Inner along-bounds shrink cover further, so more poses read the cap. Report every built→refused by name with its enclosure, and stop if there is any.

New commits only. Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
