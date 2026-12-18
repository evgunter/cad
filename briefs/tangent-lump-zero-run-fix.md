# PR 9565 — the Zero-run arm, as the designers converged (fix pass)

Work on `heldrecords/tangent-lump-shared-run` (PR 9565). Two designers
weighed the review's MAJOR (the Zero-run arm read at the bound's own
reach). Probe evidence: branch `heldrecords/design-zero-run-A`
(e3d936e09, 0a148defb, `PROBE_SPLIT=1`). Do this:

1. **Split case N out of LocusOnly.** In `touch_reach_of`, the
   empty-runs branch (`SharedRun::on_no_run()`) is case N: the faces'
   interiors share no length of the locus and only cross it at a point.
   It is not a Zero run. Give it its own `SharedRun` value and remove
   `on_no_run` from geom-brep. The sector reading takes N down today's
   own-reach path (as Unkept does), as a NAMED STAND-IN: say so in the
   doc, with a row. The at-rest `contact_verify` table must keep its
   current verdict for N (it holds on first order today). Check this in
   the verdict diff. Fix `GluedPairs::shared_run`'s doc, which names
   the wrong condition. Measured on A's probe: all 152 LocusOnly hits
   in `sheets_part_on_slanted_rims` were N, and all 5 rows build after
   the split.
2. **True Zero run: the touch gives no side for that bound.** It reads
   neither the other carrier nor a departure against that face. The
   side comes from the other body's cell that does lie beside the
   bound.
   - The line-cone membership has the other sheet in hand, so it
     abstains NOW: a Zero-run sheet is dropped from that bound's
     membership.
   - At callers that cannot yet reach the neighbouring cell
     (pair_search/pair_codes, across_tangent, the folded germ,
     flank_keys, recl_sectors' descent): hold `On` as a MARKED interim
     (doc on `TouchSide::FirstOrder`: "At a Zero run, On means this face
     does not decide the bound; the departure read after it is a
     stand-in until the touch abstains"). File one row per caller,
     or one row listing them, whichever is cleaner.
   - If every touch abstains for a bound, that is a typed
     `ClassificationInvariant`, never `On`.
   - `side(reach).unwrap_or(On)` goes. Nothing swallows an escalation,
     refusal or Indeterminate.
   - A's measurement: with On held, 14 of the rods' 16 true-Zero bounds
     were then decided Out by the line cone's departure_side, read at
     the bound's own reach against the absent half-wall's carrier.
3. **Rows** (heldrecords, `python3 scripts/work.py new ... --kind issue`):
   - Extend `the-pierce-lane-reads-a-glued-tangent-sectors-second-order-at-its-bounds-own-reach`,
     or file beside it: a true-Zero pair whose departure against the
     absent face reads DEFINITE. Cite the 14 of 16.
   - Case N and Unkept read at own reach as a stand-in. Remedy: the
     per-bound arm, min(own face's first exit along d, other face's
     first exit along d), never the bound's reach.
   - The per-caller interim On from 2.
4. **The tier 3′ text** (`crates/topo/README.md`): after "…a definite
   run levers the second order.", add exactly:
   "A reading of one direction off the locus is levered at how far
   both faces run that way; a face pair that does not both run there
   does not decide it. Two faces that hold no length of the locus in
   common do not touch along it; they touch at a point, and each
   direction off it is levered at how far both faces run that way."
   Ev is asked about this on the PR. Do not add status words
   ("proposed").
5. **Today's means:**
   - A bound's side reads the run on its own side of the locus
     (per-side, from FaceRun's enclosures), where a stretch is kept.
   - `Beside` stops levering at the greater side's run for a bound: a
     bound reads its own side's run.
   - The pair's census and table number stays the greater side, as
     ratified.
6. **Pins:**
   - Turn the review probe (`review_probe_a_zero_run_decides_a_side_at_the_bounds_own_reach`)
     into a pin: a true Zero gives no side at both reach 0.5 and 1e-4.
   - Adjust `tangent_lump_is_three_outcome_honest_on_the_arm` by design.
   - Keep the rods pin and the slanted-rim rows green.
7. **Evidence:** a per-test diff vs the merge base, as before: topo,
   editor-core and sweep at default ε, plus topo and editor-core at
   1e-12. Report built→refused and refused→built.

PR body: do NOT edit the top section headed "Question for Ev"; the
orchestrator owns it. Rewrite the rest to match the code; drop the
"Ask, non-blocking" section and the A/B/C list (the question above
replaces them). Report to the orchestrator when pushed, with the gate
state.
