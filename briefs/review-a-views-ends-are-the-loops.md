# Review: PR 11080, a loop's view is cut at the ends it is asked for

Common brief: `briefs/reviewer-common.md`. Implementer's brief: `briefs/a-views-ends-and-from-computed-off-the-dual.md`, whose unit 1 lists options that a later ruling replaced: the end and the cut are both in `T`, the opening is moved by the whole turns first, and nothing is subtracted from an end. Row: `work/scalar/a-loops-restated-view-states-its-ends-through-from-computed.md`. Size M, a single full review.

**Frozen head `441e1df6f247073c65df0eb3383f3516232ed038`**, merge base with main `da1eed6f3501dad4af9bc5a3b3bef033255f4dae`. The code is `crates/geom/src/curves/nurbs/cut.rs` (new, 350 lines), `clamped_view` in `crates/geom/src/curves/periodic_nurbs.rs`, and its callers. Ratified: DESIGN `[scalars]`; DL5.2 in `crates/geom-core/README.md`.

## Claims to falsify

1. **A view is the loop.** At a dual, a view's points, tangents and motions are the loop's, with ends that move in any way, at any whole turns, on the loop and on it run back, and with an end at a knot, beside one, and on the first or last knot of an opening. The implementer has rows with one loop that stretches. Draw your own loops, with weights that are not one if the type allows them, with **poles** that move as well as knots and period, and with the two ends in one knot span.
2. **An end at a knot that moves otherwise**: the knot is left outside and the end is inserted on the view's side, which is "that side's polynomial". For a view whose end moves *past* the knot, that is the loop's point to second order only, the loop being C² there. Who reads a third derivative, or a finite step past the end?
3. **Inside the two turns nothing moves by a bit** at `f64` and `Interval`. And at `Sym`: what is an end's expression now, and what was it? A comparison that was proved by expression, or that was left undecided because the end was opaque, may answer otherwise: look for a reader of a view's end knots at `Sym` whose verdict changes, in both directions.
4. **`one_quantity`** says that two parameters are one. By value at a scalar that carries a value only, by expression where there is one, and never at a dual. Is it right at `Sym<Interval>`, where a value is a box? At `Interval`, two different numbers rounded into one point? Which way does each mistake go?
5. **The ratio that is taken from the far knot** (`touches(u, hi)`): when does that arm run, and does the piece stay the split's to the bit where it does not?
6. **Two implementations of one thing?** `cut.rs` runs knot insertion by de Boor's triangle on held knots, and says that it is "the arithmetic of the plan-based split". `NurbsCurve3::split_at` still has the plan. Could `split_at` be `between`, or `between` be the plan with its ratios in `T`? If one of the two can go, say how much work that is, and whether the surfaces' split has the same question.
7. **What a dual's readers do with an end that moves.** The row lists where a view is stored: `EdgeCurve`'s reading, `replace_face`, `offset_axial`. Does each then read a point of the view at a parameter that moves with the end, or at a constant? Take an edge on a loop whose end moves, whole turns off, and compare the stored reading's end point with the edge's vertex, tangent and all. That is the case for which this PR exists.
8. **The memo**: `sharing_speeds` hands a view the opening's speeds. Is that still right for a view whose ends are cut in `T` and whose knots moved?
9. **Refusals**: no view of an everyday loop refuses that did not, at `f64`, `Interval` and `Sym`, at ε 1e-6, 1e-9 and 1.37e-12. The implementer counts them over the fast sets. Look at an end that a caller rounds an ulp to either side of a knot, a period that is not exact in binary, and thousands of turns.
10. **The time**: a view's cost on both trees, at `f64` and at `Interval`, on a loop of 11 knots and on one of 500.

## Style lane

As the common brief. The module docs of `periodic_nurbs.rs` and `cut.rs` carry the argument: is each sentence true, and is any said twice?

## Running things

`geom`'s rows build in little time, and most of the claims can be shown there. Claim 7 wants `geom-brep` or `topo`. The fast sets run in the lane, so do not repeat them. `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, a target directory for each worktree. Start long runs in the background and end the turn, so that messages reach you.
