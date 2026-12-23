# Review brief: PR 9957, a foot reads its spline's rounding scale off the net

- **The PR:** 9957, branch `scalar/a-foot-reads-its-carriers-scale-once`, FROZEN HEAD `c7e0391442d8809739bf31a1ef9561097b211b77`. Diff: `git diff origin/main...c7e0391442d`. The PR body and its one comment are the author's account.
- **Unit row:** `work/scalar/every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled.md` (P1).
- **Implementer brief:** `briefs/a-foot-reads-its-carriers-scale-once.md` on `scalar/briefs`.
- **Tier:** SINGLE, letter M, FULL.
- **Ratified text:** "Float rounding" and DL5.2 in `crates/geom-core/README.md`.
- **Your rows** go on `scalar/review-foot-scale`, pushed. Commits there carry no trailers. Your report names no model.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **The new scale bounds the rounding.** The largest coordinate of the control net is at least the size of every number a spline's evaluation rounds against, for the point and for the derivative, at `f64`. Try very uneven weights, knots of high multiplicity, a curve far from the origin and a periodic spline (its evaluation reads `two_turns`). The derivative is `C′`'s own rounding too: does `steep`'s lever cover it, and did it before?
2. **No bracket is posed steep that was not before.** The author says the new scale is never smaller than the cover's. A cover's box is a hull of restricted pieces rounded outward, so check whether it can stand above the net's largest coordinate, by how much, and whether that matters.
3. **What a larger scale costs.** Where a light-weighted control point stands far from the curve, the new scale is much larger, and a foot that was posed steep may not be. The suites show no case. Build one: how far must the control point stand before a foot refuses or changes its reach? Could a carrier the kernel makes (a fitted section, a revolved or lofted rim, an imported STEP curve) be there?
4. **The held value cannot go stale.** Every way to build a `NurbsCurve3` or a `PeriodicNurbs3` from another leaves the lock empty or keeps the same net: a transform, a scalar map, a reversal, a parameter rescale, a split, a knot insertion, a `Clone`. Nothing writes `control` after the lock is filled. It holds no node of a symbolic session.
5. **An `Interval` foot never read the scale.** So not reading it moves no answer. Check every route through the search, `Enclosed::lever` and every reader of it, and what a dual does.
6. **`posed` asks the same questions as before.** The change from `pose_at` and `posed_lever` to `steep_lever` is a rearrangement, and the order of evaluation matters nowhere, at `unposed-sign` included.
7. **The rows can go red.** The counting row reds if the cover comes back, and if the scale is read by a pass per foot. The bounding row reds if the net's scale leaves out a control point. Find a wrong scale that stays green.
8. **The counter counts what it says**, on every scalar, and its one extra call does not break PR 9880's own rows when both land. It costs nothing in a build without `test-support`.
9. **The time is back.** Run the cone bite (`cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section`, ε 1e-12) on this head and on its base, on an idle machine. The author says what is left over comes from PR 9591 (the drum pair does more work) and from the one-arc walk (the cone bite). Is that what a profile shows? Is anything of the foot search still worth taking out?
10. **The sweep is complete.** No other reader covers a whole carrier once per query on a path a march takes. `composite/walk.rs`'s `lever_length` was left and not examined: is it the same defect?
11. **The three filed rows are accurate**, at a sensible priority. The one at a dual says each foot bounds the carrier's speed again. Did PR 9203 cause that too, and if so should it have been fixed here?

## Running things

- Hosted CI runs normally again. The PR is a draft, so no gate has run on it; the author's local runs are in the PR body. Do not repeat the fast sets.
- Memory is tight: `CARGO_INCREMENTAL=0`, one target directory, and fewer jobs if a build is killed.
- Aim to report within about 90 minutes. If a claim is not settled by then, say so and what would settle it.
