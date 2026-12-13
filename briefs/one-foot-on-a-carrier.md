# Unit brief: three feet on a carrier are one foot and one admission

**Branch** `scalar/one-foot-on-a-carrier`. Its base is PR 9147's head `4c9c76dfddd8e5600e7020c5236ff764ce374d35`.
- Merge `scalar/the-door-takes-the-enclosure` when the orchestrator names its door commit (below), and follow that branch as it moves.
- Open the PR against main, with "stacked on PR 9147 and on `scalar/the-door-takes-the-enclosure`; merges after both" as the first line of its body.

**Row** `work/scalar/stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door.md`, whole, above all "What each check bounds and what its readers decide on" and "Weighed (2026-12-13)". This brief is its other half.

**Ratified text** `crates/geom-core/README.md` DL5.2, as ruled on `[ev]` PRs 8145 and 9134: a stored number is admitted by the residual of the equation it solves, inside the enclosure its search proved. For a foot, that residual is its offset along the carrier. A further condition (a corner within ε) is a decision read at the admitted value.

**The designers' record** is on branch `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind`, file `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind.md`. Read only that file. Both designers say these are one value with three solvers today, and should be one foot and one admission. Designer B gives the residual: the along-residual `C'(t)·(P − C(t))`, with its proved enclosure.

## The sites

Each is named in the row, with the readers of each.
- `topo::replace_face::carrier_foot`: an edge's re-anchored end, Newton's foot from `SplineFoot`, checked by its caller with `gap_within_eps`.
- `geom_brep::pair_section`'s `polished`: the kept value, held by an `f64` window and then decided along by `foot_along`. The other two calls are places and stay.
- `geom::Curve3::polish` (`on_carrier.rs`), with `Foot::on_carrier`: the polish iterate is re-centred at an enclosure scalar through `from_computed`, which gives a `Dual<Interval>` a zero tangent there, and then admitted by its gap.

## What must be true

1. **One foot.** A foot of a point on a carrier has one search, at f64. It proves an enclosure of the along-residual's root (a bracket with proved opposite signs on a monotone piece, or a box a contraction proves), and that enclosure is the door's type from `scalar/the-door-takes-the-enclosure`. It is admitted through `decide_admit` on the along-residual at `T`.
2. **The three sites take it.** Each site's present check (a corner within ε; a window; a gap in the band's zero) stays as a decision read at the admitted value, decided for every candidate within the reach where its readers read along (the row lists them: `re_ask_on_pair`, `must_carry_over_edge`, `set_edge_curve`, `split.rs` `tangent_piece`, `boolean/join.rs`'s readers, `within_span`).
   - Where a reader cannot decide for every candidate, it refuses with the reach named, or keeps its present behaviour and says why.
   - No `from_computed` remains at these sites.
3. **At a dual** the foot is read on its value channel (DL1): it is its base's, bit for bit. No zero tangent is minted.
4. **What moves.** Measure every row whose answer moves, across `geom`, `geom-brep`, `topo` and `sweep`, and the python suite where the feet are reached. Say why each new answer is right.
   - Re-anchoring is in every fillet and offset, so if more than a handful of everyday bodies change answer or refuse, STOP and report the list.

## Rows

- An enclosure row against an exact or high-precision oracle: the admitted foot's enclosure holds the exact foot, on a line, a circle, a cubic, and a near-tangent case where the foot's root is shallow. Include a mutant that narrows the enclosure by one band.
- A dual row: the foot at `Dual64` and at `Dual<Interval>` is the base's.

## The other lane, and the order

- `scalar/the-door-takes-the-enclosure` changes `decide_admit` and pushes that commit first. Until the orchestrator names the commit to you, work on the foot's search and its enclosure, and read the readers. Do not edit `geom_core::solved`.
- Do not edit `replace_face::corner_of_root` or `offset_derive::plane_spline_root`: they are the other lane's.
- Tell the orchestrator if you need the door to take a shape the other lane did not give it. It is a design point between the lanes, not one to settle by editing the other lane's files.
