# EMBEDCORNER: review of lens-1e12 (PR 9811), SINGLE review (letter S), FULL

**What you review:** PR 9811, `embedcorner/lens-1e12`, frozen head `08dda488c9eb14a7ea5f8faa01a269e4b5f340e0`
(base main; `gate ok` success). Row: `work/embedcorner/main-red-the-lens-slivers-interval-row-is-red-at-1e-12-since-it-landed.md`
(P1). Implementer briefs: `briefs/lens-1e12.md` (the trace) then `briefs/lens-1e12-pin.md` (the orchestrator's
ruling and the pin). Common terms: `briefs/review-duet-common.md`. Read the PR body: it holds the trace, the
evidence and the mutants.

The unit is test-only. `crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs` was red at ε 1e-12:
at `Interval`, its turned and mirrored poses refuse the split with a minted section's `SurfaceResidual`
escalation (`carrier_on_surface_*`, cause Indeterminate) instead of the `split_ring_path_turn` refusal the row
already excused. The PR pins that refusal, for those two poses, at `Interval`, below ε 1e-9, naming CONIC's open
row `work/conic/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md` as the cause and the
condition for removing the pin; it adds lines to that CONIC row. The ruling to pin rather than narrow is the
orchestrator's; you may argue it is wrong, as evidence.

## Claims to falsify

1. **The refusal is honest.** The residual's enclosure straddles zero (centred within ~2e-16) and its width
   (±1.18e-12 turned, ±1.27e-12 mirrored) comes from the arc-held tilted section's construction, not from a
   wrong carrier, a wrong surface or a defect in this program's code. A carrier truly off the wall, hidden by the
   pin, is a MAJOR.
2. **The pin is narrow.** It accepts only the minted edge's `SurfaceResidual` escalation on the drum's own wall,
   cause Indeterminate, predicate `carrier_on_surface_*`, at `Interval`, turned or mirrored, ε < 1e-9. Any other
   refusal still reds the row. Find a refusal it wrongly accepts, or a mutant that should red it and does not.
3. **No `Embedded` reading is lost.** Neither pose builds at `Interval` at any ε (at ε ≥ 1e-9 both refuse at
   `split_ring_path_turn`); as built and a hundred units out still read all three verdicts at every ε.
4. **The row is green** at the default ε, 1e-6, 1e-9 and 1e-12, at both scalars (hosted probe 51201904703 for
   1e-12 and the slow set).
5. **The mutant evidence holds:** dropping the new acceptance reds the row at 1e-12; the point-station kernel
   variant (K) reds the pin while accept-any (M2) stays green.
6. **The docs are honest:** the pin's doc, the CONIC row's new lines (and its unchanged status) and the PR body
   say no more than was measured, and the removal condition is right (the turned pose reaches
   `split_ring_path_turn` once the anchor narrows; the mirrored one also needs the parameter read narrowed).
7. **Precedent and fit:** `sweep::split_section_rings::the_anchors_interval_loss` and `tongue_rows` pin the same
   CONIC row's loss. Say whether this pin is consistent with them and with `work/embedcorner/program.md`'s
   "or pinned refusing at a named exit".

Run what you need (probes, mutants, other ε). Report on the verdict ladder with MAJOR / MINOR / NOTE counts, each
finding DEMONSTRATED or BY-INSPECTION, plus the style questions of `docs/prompts/reviewer-style-lane.md`. Do not
push to the PR branch, comment on GitHub or merge. Your lane's commits (probes on your own branch only) carry NO
Co-Authored-By trailer, and your report names no model.
