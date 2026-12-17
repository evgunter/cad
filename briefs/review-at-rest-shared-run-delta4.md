# DELTA review 4: PR 9314 (heldrecords/at-rest-table-reach), 2855f1ca21 → bf75719ba9

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`.

Delta review 3 (2855f1ca21) found two MAJORs in `geom_brep::FaceRun::of_chart`:
- MAJOR-A: a boundary along PART of the locus zeroed that side over the whole locus.
- MAJOR-B: a winding loop was lifted as one block, so a boundary just past the seam read a turn away.

Its probes are on `heldrecords/review-at-rest-shared-run-d3-probes` (cfbd8685e); run them with REVIEW_ASSERT=1. Fix pass 3 was built against `briefs/at-rest-shared-run-fix3.md`. The PR also merged origin/main (8097d26c3e), which took 9384's merged README text.

What the lane says it did:
- **MAJOR-A.** (0, 0) applies only where the on-locus steps cover the locus's runs on that side (for a circle, where the face stands along it). Otherwise lo = 0 and hi is read from the rest of the face, and the two-ended decide refuses.
  - Q1's complement now reads Straddles, not LocusOnly. Check that this is right and is not a built→refused.
- **MAJOR-B.** Each step is lifted by its own nearest copy, and the per-loop lift is gone. The nearest_copy tie now prefers the fewest turns.
  - New: hi is the greatest, over points along the locus, of the nearest far reach of the steps over each point. **Check that this is still an upper bound on the true first exit everywhere**, especially with several steps stacked at one point along the locus, with copies, and with a ring.
- **End to end** (`sweep/tests/a_notch_beside_a_tangent_ruling_reads_its_run.rs`):
  - The notched rod against the half rod now refuses TangencyUnsupported; at 2855f1ca21 it built.
  - The seamed notched rod builds like the plain rod at 1e4 bands.
- **Style:** S-d, S-e, S-f, and the tip note.
- **Round 12** (e3b0adcac7 against 8267db46c2): no test changed status at either ε. Two 1e-12 slices ran on the fast set.

Check:
1. Re-run the d3 probes and the Q1–Q5 pins at three ε.
2. Try to break the new hi and the covering test. Cases:
   - a boundary along the locus over all of one run but not another;
   - a locus with several runs;
   - an on-locus step that covers the run only up to a band gap;
   - a circle locus with the face standing along only part of it.
3. Check that the tie-break change in nearest_copy moves no other caller's answer (grep its callers).
4. Check the merge of main: the README text from 9384 lands unchanged, and the any-climb-pins.counts deletion is right.
5. Spot-run the touched suites at both ε. Do not re-run the whole slow set.
6. Style, per reviewer-style-lane.md.

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. Push probes to a `heldrecords/review-at-rest-shared-run-d4-*` branch, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
