# DELTA review: PR 9336 (heldrecords/mirrored-cross), 2c8e2d1862 → f92d8caa3

Follow `docs/prompts/reviewer.md` and `briefs/common.md`. This is a delta review: the FULL review of 2c8e2d1862 found place_root sound, and its findings are below. Review the fix pass. Re-open earlier findings only where the delta touches them.

The full review's findings, with what the lane says it did:
- **MAJOR 1:** whole_turn recorded by lane. Now read by geom_core `Period::whole_turn` on `Extent::between(t0, t1)` at `turn_defect_rate`, under `CURVE_PAIR_SPAN_WHOLE_TURN`, and an undecided reading escalates. The structural reading was rejected (197 mint sites).
  - **Check:** both lanes now give the same answer AND the same trail at τ, τ ± 1 ulp and near-τ spans. A whole-turn read at the band cannot call a span whole that is not, or not whole that is, where the end rule depends on it: try spans a band off τ, and a radius far from 1. A reading that escalates where the old exact identity decided is acceptable only if it is no built→refused.
- **MAJOR 2:** witness_params is lane-dependent at an end. Main's naming is restored, F31 and C5 are narrowed, and a P3 is filed on onecopy. The lane reports the meet probe at 302 parted, the same set as base. Re-run `probe_meet_of_two_arcs_of_one_circle_lane_logs` and `probe_witness_params_at_an_end` (your earlier branch `heldrecords/review-mirrored-cross-build-a3f91c`) against the head.
- **MINOR 3 to 4, NOTE 5, docs, style:** check each claimed fix.
  - Spiric and periodic-spline roots are now named about the middle: a behaviour change. Check that it is sound and pinned.
  - EndRun and Joins are re-exported.
- **Rows filed:**
  - `work/onecopy/witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane.md`;
  - `work/heldrecords/a-raw-atan2-parameter-is-compared-against-span-ends-without-a-copy-rule.md`;
  - `work/heldrecords/a-wide-box-at-a-whole-turns-seam-is-named-by-the-side-it-straddles.md`.
  - Check that each is accurate and that none is a defect this PR introduced.
- **Evidence:** the lane reports no test moved in the sweep at either ε and no built→refused. The 1e-12 tail of the four-crate slice past the 180-minute cap is unmeasured. Spot-run the movers and the parity rows at both ε locally.

Lead the report with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. Push probes to a `heldrecords/review-mirrored-cross-delta1-*` branch. Do not push to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
