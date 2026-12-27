---
id: an-edge-on-a-loop-builds-its-clamped-view-again-at-every-certification
kind: issue
title: An edge on a periodic cubic builds its clamped view again at every certification, and a reading made on the view with it
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the trace of `a-boolean-builds-one-spline-again-and-computes-its-meters-again`
(2026-12-24, "Traced").

## What

An edge on a `geom::PeriodicNurbs3` stores the loop and an interval, and
its checks read the loop's clamped view over that interval
(`PeriodicNurbs3::clamped_view`: two knot insertions, or the base opening
copied). The view is a curve of its own with cells of its own, and it is
dropped with the check. Each certification builds it twice:

- check 0, the session box: `session_box::edge_in_box` through
  `Curve3::cover_over`;
- `certify::ReadSpec::of`, for every check after it.

An edge is certified again by the door that mints it, by its restatement,
by the vertex fusion's rebase, by the graft and by the gate. So ball ∪ rod
builds 82 views this way, 42 in check 0 and 40 in `ReadSpec::of`, for its
8 pairs of loop and span: 0.54 × 10⁹ of its 31.4 × 10⁹ main-thread
instructions. With 18 more views elsewhere, 8 of them
`ring_path::SplineArc::of_section`'s, all of them are 0.60 × 10⁹, and
0.69 of 23.8 on ball ∖ stub.

**What is read on a view goes with it.** The contact reader (PR 9707)
takes the view's speed span by span
(`contact::RowSpans::of` → `NurbsCurve3::span_speed_upper_bounds`), once a
certification: 44 passes for 8 views, 4.01 × 10⁹ on ball ∪ rod and
2.24 × 10⁹ on ball ∖ stub. That is 13 % and 9 % of the operation, and
about five sixths of it repeats.

| door (ball ∪ rod) | passes | distinct views |
|---|---|---|
| `mef_chords`, a chord minted | 14 | 8 |
| `join_vertices_onto`, the fused edges rebased | 8 | 4 |
| `restate_edge`, an edge described on the partner's face | 8 | 4 |
| `graft_door` | 4 | 4 |
| the gate's re-validation (`validate.rs`) | 4 | 4 |
| `edge_wedge::fold_of` | 4 | 4 |
| `mekr_cycles`, a ring joined | 2 | 2 |

Two more readers of span speeds hold no table: `ring_path::spline_crossings`
through `curve_pair::walk::Read::of` (5 passes, 2 distinct, 0.46 × 10⁹)
and the ones of
`work/sect/a-nets-speed-table-is-rebuilt-on-every-ask.md`.

## The choice

Two parts, and the second alone buys nothing here: the span speeds have to
be held on a curve, and that curve has to outlive the check.

The span speeds held on the net, as `accel_spans` is, is the tesslane
row's. For the view:

1. **The loop holds its views**, keyed by the span's two ends, bit for
   bit. True by construction (a view is a function of the loop and the
   span) and every reader gains, check 0 included. But a stored loop then
   keeps a view of about 500 points for every span ever asked, and nothing
   trims it; `NurbsCurve3::with_span_memo` leaves the same kind of table
   to one question's edge for that reason. It would have to take the
   edge readers alone and not a window of a walk.
2. **The edge holds its view** beside its certificate, and a door that
   keeps the loop and the span hands it on, as the locus certificate is
   handed on (`certificate-over-a-span`). It is dropped with the edge. The
   hand-over has to be checked where it is taken (one loop by its `Arc`,
   one span by its bits), since an `EdgeCurveSpec`'s fields are public and
   a view carried in one would be a caller's word.
3. **The readers read the loop.** The contact reader needs span speeds and
   span rows, and the loop's own nets have both on every knot span but the
   two that the interval's ends cut, where the whole span's bound is
   looser. No view is held. It changes what is read, so it is a change of
   bound and not only of cost.

Whichever is taken, check 0 and `ReadSpec::of` can share one view inside
one certification: about half of the 0.54 × 10⁹.

## The speeds are held (2026-12-24)

None of the three was needed for the readings. A view is the loop's
two-turn opening cut at two parameters, and a cut moves only the windows
at its two ends: every other span has the opening's knots, controls and
weights, value for value. So a view takes the opening's cell for each such
span (`NurbsCurve3::sharing_speeds`, checked by value where it is taken),
and what one view reads the next is served. What a loop holds is bounded by
its own knot spans, however many views are asked. A view past the two turns
has restated knots, and shares nothing.

A loop run back holds its two openings turned
(`geom::PeriodicNurbs3::reversed` shares them with every run-back copy of
the loop), so a view over a whole turn is one of them and cuts nothing
once it is read.

`contact::RowSpans::of`, 66 calls either way: on ball ∪ rod its speeds were
3.62 × 10⁹ instructions, and on cone ∪ rod, whose edges are not on loops,
all of it goes from 11.74 to 0.05 × 10⁹.

**What is left is the building of the views**, 82 of them on ball ∪ rod by
the count above, 0.79 × 10⁹ of 30.1 × 10⁹ instructions. Of that 0.03 × 10⁹
is the comparison that shares the cells. The choice above stands for it,
and one view shared by check 0 and `ReadSpec::of` is the smaller part.
