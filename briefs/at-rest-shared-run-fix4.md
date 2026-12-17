# at-rest-table-reach: fix pass 4 (PR 9314, from bf75719ba9)

Delta review 4 (session_01BJC3B3ZDJmk5W6DpySUuSh) found it NOT MERGEABLE, with 1 MAJOR, 1 MINOR and style S1–S8. Fix pass 3's MAJOR-A/B fixes hold, as do Q1's Straddles, the merge of main, and the covering test.

The probes are on `heldrecords/review-at-rest-shared-run-d4-probes` (ab1cafe82): d3 P1–P3 and D4-P1..P4. Run them with `REVIEW_ASSERT=1 cargo test -p geom-brep --lib review_d -- --nocapture`. Port them as pins.

**The principle for this pass: an enclosure that is too wide only refuses; one that is too narrow glues.** Prefer bounds that are true by construction over tight ones.

1. **MAJOR-1: hi under-reads** (farthest_first_exit :517-579, fed at :364-365).
   - A step reaching the locus is entered as a cover on both sides, though it stands on one. With hi taken as the min over the covers, D4-P4 reads plus (0, 0) and the pair reads a silent LocusOnly. Fix 3 introduced this.
   - **Ruling:** go back to hi as an upper bound by construction: the greatest far reach on that side of any step, with each step at its own copy, capped at the quarter turn. That is the pre-fix-3 form with fix 3's per-step lift.
   - "P1-review's wall to −4 read the cap" is then an over-read, which is sound: it only widens the enclosure.
   - Take the tighter min-over-covers form only if round 13 shows a built→refused that needs it. Then a step may cover a point only on the side its pieces stand on there, and the doc must prove it an upper bound. Report before taking that route.
   - Retire farthest_first_exit's false invariant (S3), and fix SideRead's doc (S4).
2. **MINOR-1: a step's pieces are lifted as one block** (crossing() :651-699).
   - **Ruling:** lift each piece by its own nearest copy, one lift for every reading (S-c). Pin D4-P3.
   - Correct the PR body's "one lift for every reading here" once it is true.
3. **The nearest_copy tie-break** (check 3: it moves of_chart answers in two cases, (a) and (b)). Once 1 and 2 are in, (b) should move nothing. For (a), a box straddling the antipode: make the placement read both sides, or pin what it does. Say which in the PR body.
4. **Style:**
   - S1: one bracket-and-turn helper, used by both covers() and farthest_first_exit (or its successor).
   - S2: one domain list.
   - S5: name the held side once.
   - S6: say in the test's doc that the seamed-notch row is not MAJOR-B's guard, and fix the module doc on unions, or make the assertion match it.
   - S7: the body's sentence on transversal crossings must cover the far side. Pin hi on the far side of a touching step (D4-P4).
   - S8: trim the of_chart doc to the rules, each stated once. Comments say the why, at the site, and do not repeat it.
5. **Evidence:** round 13, slow set, both ε, at the merge base. Report built→refused by name with its enclosure, and stop if there is any.

New commits only. Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
