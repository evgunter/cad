---
id: an-edges-parameter-ends-enter-a-carrier-piece-as-constants
kind: issue
title: An edge's parameter ends enter a carrier piece's knots as f64 constants, read through their bracket
status: open
opened: 2026-10-11
priority: P2
refs: [4708, held-value-equalities-decided-on-the-value-channel]
cost: M
---


Found by the review of PR 4708 (`nurbs-weights-and-knots-are-the-scalar`
u4), R2's F3. These sites were deferred to "u4" by #4703's fix pass, and
u4 does not move them.

The geom-brep sites that cut a carrier to an edge take the edge's
parameter ends as `f64`, through the bracket of the edge's parameter
enclosure, and enter them into the piece's knots with `T::from_f64`:

- `geom-brep/src/edge_nurbs.rs`, `edge_piece`: a piece end that is no
  carrier breakpoint is `T::from_f64` of `t0.lo()` / `t1.hi()` (the
  `Knots::restructure` fresh entry), from `analytic_rung3`.
- `geom-brep/src/pcurve_cache/projected.rs`, `net_param`: the same for a
  projected image's piece ends (shared with partition and halving
  breaks, which are genuine constants).

At `Sym` the edge's parameter is a value in `T`, so this is a computed
value entered as a constant. The gate lists both as
`launders(an-edges-parameter-ends-enter-a-carrier-piece-as-constants)`.
A related, sound case: `edge_nurbs.rs`' `chart_image` re-expresses
the chart image on the carrier's `f64` domain, and `entered` enters its
knots through the net entry's lift (`geom_core::solved::admit_net`), so the image's end knots are unknowns rather
than the carrier's held ends, and an identity between them cannot
discharge.

The fix: hand the edge's parameter ends (and the carrier's held domain)
to these sites in `T`, and build the piece's end knots from them. A
certification-ring caller that has only the bracket keeps the bracket's
ends, as the certificate's own data.

## The same shape at the knot doors, 2026-11-24

Found by `from-f64-is-split-by-where-the-number-comes-from`, which read every `from_f64` site against DL5.2's four sources (`crates/geom-core/README.md`). These enter a caller's `f64` parameter as a knot the carrier then holds, and are none of the four; each is listed `owed` to this row in `scripts/gates/from-f64-sites.tsv`, beside `edge_piece` and `net_param`:

- `geom_core::spline::knot_values::Knots::on_domain` (`lo`, `hi`): the ends a carrier is re-expressed on.
- `geom::curves::nurbs` `inserted` and `geom::surfaces::nurbs` `map_u_columns`, `remove_knot_u` (four): a knot a plan brings in at the caller's `f64` parameter where the carrier holds no value for it.
- `geom::curves::periodic_nurbs` `restated` (2026-12-24): the two ends of a
  periodic loop's view cut whole turns away. They are the asked `f64`s,
  entered through `from_computed`, so at `Sym` they are unknowns and not
  constants.
  Taken at `T`, they would move with the edge.

## `restated`, read for a smaller fix (2026-12-24, `scalar/the-last-numbers-with-no-tangent`)

It stays owed, and its fix is this row's: there is no final step that is
`restated`'s alone.

**What the number is.** `PeriodicNurbs3::clamped_view` takes its span as
`f64`, so the ends that reach `restated` are places on the loop by type.
`Curve3::clamped_net` holds the caller's ends in `T` and drops them to
their value channel one call above; those are the ends the view should
state. The other callers hold `f64` (`step-import`'s `opened`,
`props/loop_area.rs`' concrete `Interval`), or a window in `T`
(`cover/readings.rs`).

**What a dual reads today is right for a view at fixed places**: the
knots, the poles and the stated ends all move as the loop does, and the
view evaluates to the loop's own derivative
(`at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut`,
`at_a_dual_a_whole_turns_shift_moves_with_the_period`). What is lost is
the motion of an end that the caller's edge moves.

**Why the end cannot be taken in `T` at `restated` alone.** The piece's
end poles are inserted at the cut, and the cut is a constant of the loop.
Stating the caller's moving end over poles cut at a fixed one makes a view
that is no longer the loop at a dual. So the end and the cut go to `T`
together, in one change:

1. `clamped_view` takes its ends in `T`, and a caller with only a bracket
   or a number says what it is;
2. the cut is made at `T` (`NurbsCurve3::split_at` and `inserted`, already
   on this row), at the caller's end less the turns of the held period;
3. where an end falls on a knot by value, the view is cut at that knot
   today. The knot and the end can move differently, so the cut there
   needs the end inserted beside the knot, and not in its place;
4. a cut less whole turns has the bits of today's `s0 - shift` where the
   period's turns are exact. The interpolated loops' period is 1. Whether
   any view of another period moves a bit is not measured.

**2026-12-25:** SCALAR takes `restated` as a row of its own,
[a-loops-restated-view-states-its-ends-through-from-computed](../scalar/a-loops-restated-view-states-its-ends-through-from-computed.md).
The other sites stay here.

**2026-12-25, `restated` is gone** (`scalar/a-views-ends-are-the-loops`): a
loop's view is cut at ends held in `T`, by `NurbsCurve3::between`
(`crates/geom/src/curves/nurbs/cut.rs`). It takes a shift of the knots and two
ends in `T`, inserts each end over the span that its value channel lies on,
and keeps no knot at an end's place. What it is and is not to the sites left:

- `edge_nurbs.rs` `edge_piece`: **it can serve this one**. The piece is a
  carrier between an edge's two ends, which is what `between` cuts. Two things
  are owed: a public door, since it is private to `geom`'s curves, and a check
  that `analytic_rung3` reads a piece on the carrier's own knots, since
  `edge_piece` breaks its net at full multiplicity at each one.
- `split_at` and its `inserted`: **it runs on the same cut now**, on both sides
  of its parameter, in 2D and 3D. The parameter is still a caller's `f64`
  entered through `inserted`, so what is left there is its signature and its
  callers.
- `insert_knot` and `refine_knots`, the other callers of `inserted`: no. They
  leave the knot inside the net, and `between` clamps at it.
- `projected.rs` `net_param` and `held_param`: no. They enter a parameter of an
  image or a break of a partition, and cut no net. They need the edge's end
  handed to them in `T`.
- `Knots::on_domain`: no. It maps knots and inserts none.
- `surfaces/nurbs.rs` `map_u_columns` and `remove_knot_u`: no. They are a
  surface's, and a removal is another operation.

## A dual reaches it (2026-12-25, traced)

`held_param`'s constant arm runs at a dual in production code, by one road
that the fast sets show: `SplineArc::net` (`crates/topo/src/spline_arc.rs`),
from a spline face's boundary reading (`topo::boolean::reduce::spline_face`,
at `Dual<f64>` and `Dual<Interval>`) and from a sphere region's
(`SphereFaceRegion::on_boundary`, at `Dual<f64>`).

- The parameters seen there are middles of a halving, which a choice made, so
  their zero tangent is true.
- An arc's own end goes the same way where it is no breakpoint
  (`SplineArc::new` cuts at `t0.point_value()`), and there a zero tangent is
  false when the end moves. No test shows one.
- By reading, no answer carries it: what `SplineArc` makes of a net is only
  decided on, and a dual decides on its value.

So it is no wrong tangent today. A reader that hands out a point of such a net
at a dual would make it one.

## Read 2026-12-26 (nothing run)

The check owed for `edge_piece`: does `analytic_rung3` read a piece on the carrier's own knots, or does it need full multiplicity at each break? It already reads carriers on their own knots. `edge_piece` returns `carrier.clone()`, unbroken, where the edge covers the whole domain and wherever the weights are not one constant, and `analytic_rung3` hands either result to `ssi::certify::certify_branch` by the same call. So a net from `NurbsCurve3::between` is a shape that this road already takes.

What the full multiplicity likely buys is tightness: each knot span has its own control hull. Whether a pose that certifies today would refuse on the wider hull of a net cut only at its ends needs a run.

Also, `edge_piece` cuts at `lo` and `hi` from `carrier_net::outer_ends(params)`, so `analytic_rung3` holds both ends in `T` one line above. What it drops is the values, not the access to them.
