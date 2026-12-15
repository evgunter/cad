# Review: PR 9408 (embedchart/straight-rounding), frozen head 49f6d3028e

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md`. Design: `briefs/design-straight-to-a-rounding.md`, plus designer 1's report `git show origin/embedchart/design-straight-rounding-1:notes/design-straight-rounding-1.md`, which designer 2 converged on. Read the PR body whole.

The change, in `crates/topo/src/injective.rs`:
- `first_order`'s new `parted_at_its_vertex`: a piece whose zero is a shared vertex V alone, beside a shared edge, is parted from the partner re-presented against {V} by a plane through V. Every other piece goes against the partner's own presentation. `notch_apart` now calls the same function.
- PR 9317's straight arm (`present_plane`'s `straight`) is retired, and its unit rows are re-pinned or deleted.
- A fixture fix: the posed fixtures' normal was not flipped under the mirror pose.

## A: soundness
- **The wedge.** Is "a plane through V alone parts the off-edge piece from every piece of the partner at {V}" sound at Interval? In particular:
  - a partner reaching into the reflex sliver of a corner past straight by a rounding: it must refuse;
  - a partner coplanar with F, flush;
  - a partner that is itself straight at V (a ray ≈ −s);
  - V shared but the edge not shared on one side.
  Try to build a certified body that crosses.
- **The 13 new Embedded in sweep `near_tangent_pierce_poses`** (`a_section_edge_read_in_band_of_its_face_refuses_typed`: 7; `the_band_edge_runs_escalate_on_the_measured_value`: 6). These are oracle-built bodies at d = ±1e-9 rad, which used to refuse Departure. Their names say "refuses" and "escalate". **Are they truly apart, or is this a false certificate?** Verify independently, by geometry or an exact oracle, for at least two from each test. If they are apart, should those tests' expectations and names change in this PR? If you can't verify them, say so: that blocks the merge.
- **The straight arm's retirement.** Find a body the arm certified that the rule does not, by inspection beyond the lane's census.
- **Mutants.** Re-run M2, M6 and M7. Name a guard no row distinguishes, and mutate it.
- **The mirror fixture fix.** Does any earlier row's verdict depend on the old wrong normal?

## B: contract, couplings, evidence
- **Coupling.** `first_order`/`notch_apart` are EMBEDSMOOTH's, and `present_plane` is EMBEDCORNER's. For every reader of the retired straight arm's outputs (Zero::Past/Side from straight), verify by inspection, with file:line, that nothing still expects them. Check `past_read`'s guard and the docs that cited the arm.
- **Evidence.**
  - The door census: topo 4,525 asks, editor-core 3,371 tests, sweep 3,053 tests.
  - The 5 sweep tests the watchdog killed, and topo's slow set not run: is that acceptable, or should one be run? Run at least one if the build fits.
  - The tour walk, which is pending: check the PR body once it lands.
- **Witnesses.** The 3 named ones on the gate merge cc4e2bca86, built with the rule on and refused with it off.
- **Tracker.**
  - The new EMBEDSMOOTH P2 row: is it well scoped?
  - The row's closure.
  - The log line; and nothing in work/embedgate/.
  - Lint.
- **Docs and deleted rows.** Check the rewritten docs of `parted_at_its_vertex`, `notch_apart` and `present_plane`. Deleted unit rows: was each deletion justified, or should it be re-pinned?
- Style, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/straight-rounding-review-<a|b>`. Don't merge.
