---
id: a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local
kind: issue
title: A plane tangent to a hole at a vertex it shares alone with the hole's wall: both faces presented as points and no separator parts them (once: a thin face between an arc and a line read Local)
status: closed
closed: 2026-12-03
opened: 2026-11-22
priority: P0
cost: M
---

## Decided (PR 8059, Ev, 2026-12-03)

This plane tangent to a hole at a vertex it shares alone is a tied vertex. It is read by the second-order arm
(`a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`,
whose Decided section lists the build). In the interim it refuses typed
at once (`a-cell-holding-a-tied-vertex-refuses-second-order-at-once`).


## Finding

`topo::injective`'s `present_plane` (`crates/topo/src/injective.rs`)
hands a cell holding any curved edge to `curved_walls`, before its
line arms. `curved_walls` presents one curved edge alone
(`present_curved`, `present_wall`), or a corner of it with one other
edge (`corner_of`, `present_corner`, `vertex_corner`). A cell that
reaches across a thin plane face holds both sides of it. Between an
arc and a line, or at a curved short side with both its neighbours,
the cell holds no single corner, and the read is `Local` until a split
narrows the cell below the face's width. This is the curved form of
`a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width`,
whose strip reading covers only line edges.

## Evidence (unmeasured beyond the census)

The planar trace of the per-solid census (that row, "Count") found
ten tests that refuse with the same three-edge exit beside a thin
curved shoulder or strut, 1e-5 to 2e-6 wide:

- `wedge_end_doors` (5), and its
  `a_cut_across_a_tangent_seam_describes_each_piece_by_the_rule`;
- `review_must_carry_rule_r*_probes` (2);
- `a_short_shallow_strut_between_wide_walls_is_a_corner` (2).

Their other face exits elsewhere (`leaves_line`'s corner departure,
`decide`d negative at the vertex), so a second cause may stand behind
this one. The strip lane did not run these tests. Measure them first,
with `STRIP_TRACE` on `embed/strip-measure` or `CV_TRACE` on
`embed/gate-measure`, before reading them as this cause.

## Re-measured (2026-12-02): ten of eleven hold; a plane tangent to a hole remains

Through the census door on main `cff2be1fe6` and on stuck-typing's head
`e8d3e2cd5f` (`embedcorner/remeasure-main`, `embedcorner/remeasure-stuck`):
the census's plane/plane exits are all gone (11 tests measured, the row's
10 plus a seventh `wedge_end_doors` test). Nothing of the row's cause
(`curved_walls` reading a thin face only below its width) remains on
its witnesses. The one test left,
`wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`, refuses
on both trees at a plane × cylinder pair sharing vertex `5v1` alone, both
presented `Zero::Point`, unparted at depth 40: the plane is tangent to
the hole (by the fixture's name), so the two faces meet at zero angle at
the vertex. Banded P0 (a valid body refused at the door) and priced M on
that witness; the row is re-titled to it.

## Traced (EMBEDCORNER, lane embedcorner/tangent-pair, 2026-12-02)

The one witness left after the 2026-12-02 re-measure,
`sweep::all wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`
(`plate ∪ cutter`, `f64`, 5 of 6 door asks embedded), is not this row's
cause, and is not `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`'s
either: the trace on `embedcorner/tangent-pair-measure` (`TMP_TRACE`,
each separator's signs per piece pair) is unchanged by that unit's fix.

- **The pair**: the cutter's wall `x = 1` (plane `2v3`) and the hole's
  wall (cylinder `7v1`), sharing vertex `5v1` at `(1, 0, 1)` alone, no
  edge in reach. Both are presented as a corner at `5v1`
  (`Zero::Point`): the plane by its two edges there, the cylinder by its
  seam ruling `x = 1, y = 0` and its top circle.
- **The separator offered**: the wedge plane through `5v1`
  (`wedges_apart`), `n ≈ (1, −0.0008, −0.0008)`: the plane's piece
  leaves it at a sine of `7.67e-4`, the cylinder's is not signed
  (`None`). No graph (no curve read past the vertex). Refused
  `Uncertified { shared: Vertex(5v1), arm: Departure }` at depth 40.
- **Why no plane parts them**: the hole's wall is tangent to `x = 1`
  along its seam ruling, which ends at `5v1`, so the cylinder's corner
  at `5v1` leaves along `±y` in `x = 1`, and so does the plane's: the
  two corners' cones share a ray, and by Gordan no plane through the
  vertex signs both strictly. The faces part only at second order (the
  wall falls away from `x = 1` as `y²/2`). The bodies are owed a
  certificate (the faces meet at `5v1` alone), but no first-order
  separator gives one at any depth.

What a fix needs: a second-order separator at a vertex the pair shares
alone (for example the plane through the vertex plus the curvature
term of the face tangent to it), or a refusal that names the tangency
(`SecondOrder` at a vertex) rather than splitting to the floor. This
row's three-edge cell across a thin face is gone from the census
(re-measure row 7); what is left is this tangency.

## Closed

Read by the second-order arm (`embedcorner/second-order-arm`): at a vertex
two faces share alone, an edge of each tied there, `injective.rs`'s
`tied_apart` signs the faces weakly under the plane of the tie's ray and
parting and reads their two tied sides apart at second order. The witness
`wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` holds at
every door ask through the census door (6 of 6 `Embedded`; 5 of 6 before,
the sixth `Uncertified { Vertex(5v1), Departure }`).
