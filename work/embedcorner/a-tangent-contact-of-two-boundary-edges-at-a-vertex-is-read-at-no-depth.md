---
id: a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth
kind: issue
title: a cell holding a vertex where two boundary edges of one face meet tangent (a zero-angle corner, or a lens whose two vertices sit at one contact) is read by no presentation, so the walk splits it to the floor and refuses Local
status: closed
closed: 2026-12-03
opened: 2026-12-02
priority: P0
cost: H
pr: 8142
---

## Decided (PR 8059, Ev, 2026-12-03)

The contact is read at second order: half the run squared times the
relative curvature passes by more than the band, with the curvatures
decided apart. Where they are not decided apart, it refuses at once as
ambiguous, naming the contact. Tier 3 decides a tied vertex and keeps
it as a fact; the question reads it from the verdict
(`[topology.tiers]`). The build is cut as:

1. `tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact`
2. `a-cell-holding-a-tied-vertex-refuses-second-order-at-once` (the interim)
3. `the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify` (spike)
4. this row: the second-order arm at a vertex, built with EMBEDSMOOTH's
   `the-second-order-arm-certifies-a-declared-wedge-0-edge` (the edge half)
   as one arm

and `a-germs-second-order-sign-is-spelled-twice` beside them.

## How to build the arm (the spike, 2026-12-03)

The spike is in `measure/second-order-spike.md` on
`embedcorner/second-order-spike` (`d05bbd1aea`). It covered 301 contacts on
32 valid bodies, at `f64` and `Interval`: VS (a plane tangent to a hole), VC
(horns, lenses) and ES (EMBEDSMOOTH's End edges, NURBS and a chart pole among
them).

**The reading:** the natural per-cell enclosure of κ_rel, levered at
**tier 3's kept run**. Every contact is decided off zero and passes K·ε:
- by depth 11 on analytic faces;
- by depth 23 on the NURBS loft;
- by depth 0–10 on horns and lenses.

Once the sign is decided, the margin clears K·ε by 10⁵–10⁸. The mean-value
form decides later on 294 of 301 contacts and never decides at a pole. κ_rel
taken from tier 3's fact buys no depth.

**Five things the arm must not do,** since each refuses valid bodies:
1. **Lever at the cell's run.** At depth 40 one cap corner's cell is already
   0.86× the conceded ball, and the pole holds by 1.05×.
2. **Enclose the hull of an edge's parameters in the cell.** On the lens, the
   rim circle has both ends in the cell, so `|C′|²` encloses to 0. Enclose the
   piece that leaves the vertex.
3. **Refuse on an unbounded enclosure.** A wide cylinder cell's
   sin² + cos² encloses to 0. Split instead.
4. **Read in-band from a cell's lower bound.** At a chart pole it converges to
   a fraction of κ. The in-band refusal comes from tier 3's vertex fact.
5. **Choose the parting direction from the edges.** It is tier 3's fact.

**A witness correction:**
`tang_circle_cylinder::parallel_cylinders_that_pierce_build_at_the_closed_form`
holds no tie on this tree. Its corner at `9v1` opens about 17°, and it
refuses `Departure` at edges. It is not this arm's witness.
`wedge_end_doors::a_nested_aligned_touch_answers_every_op_but_its_crescent` is invalid: it is
TANG's open row, and the door reads it `Crosses` at 8.9e-16.

## A witness the arm must recover

`a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`. Main
certifies 8 of its census walks; the interim
(`a-cell-holding-a-tied-vertex-refuses-second-order-at-once`, PR 8153)
refuses them `SecondOrder`. They sit at three tied vertices, in each
case the tie's own two walls:
- 8v1: 4v1 against 11v1, and 4v1 against 12v1, two walks each;
- 11v1: 7v1 against 8v1, two walks;
- 12v1: 8v3 against 10v1, two walks.

On main the pair at 8v1 (the hole wall 4v1 against the boss walls)
splits from depth 0 and certifies only at about depth 6 to 8, at cells
about 0.39 × 0.06 in chart. The measurement is on
`embedcorner/tied-interim-measure`, `measure/tied-interim/head/`: the
head against main's walk in one binary. The arm must read these walks
at the cell where the interim refuses.

## Finding

Found by EMBEDCORNER's lane `embedcorner/converging-walls`
(2026-12-02), the remainder of
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`.
That unit reads a cell holding two walls with no vertex in reach
(`injective.rs`: `beside_line`, `beside_wall`, `graph_beside`), so the
cells beside a tangent contact are read down to the depth where the gap
between the two walls is still wider than their enclosures. The cells
that hold the contact's vertex are read by nothing:

- a zero-angle corner of two curves, `corner_of` finds it and
  `reading` has none for a curve whose other edge is a curve;
- a coordinate line and a curve tangent at the vertex: `leaving` /
  `leaves_line` decide no departure (`Leaves::Undecided`), and the run
  reading is no graph through a cusp;
- a lens whose two edges meet at both ends, the two vertices at one
  contact (a plane touching a bore's rim): `corner_of` returns `None`
  when both ends are in the cell.

So the walk splits every cell holding the vertex to depth 40 and
refuses there, `beside_curve`'s last arm (`Local`) or its unread-corner
arm.

## What a fix needs

A decision first: at `f64` two stored edges tangent at a vertex are
tangent only to rounding, and within about the square root of that
from the vertex the gap between them is below what an enclosure can
tell, so a reading at the vertex has to read the contact at second
order (the two curvatures, decided apart) or the pair refuses typed
there, naming the contact, at once and not at depth 40. Which of the
two is the unit's design question.

## Evidence

Measured on `embedcorner/converging-walls-measure` (census door
`TMP_GATE`, the walls at `beside_curve`'s last arm printed):

- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`
  (17 E, 64 R): cylinder cells holding both vertices of the rim circle
  and the touching ellipse, e.g. `6v1` × `16v1` at `5v3`, `6v3`; cell
  `u (0, 0.0015)`, `v (0.9992, 1.0)`.
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`
  (3 E, 8 R): the same lens at `2v1`, `5v3`.
- `tang_circle_cylinder::parallel_cylinders_that_pierce_build_at_the_closed_form`
  (56 E, 30 R): the plane's circles `8v1` and `10v3` tangent at `9v1`;
  the plane `Structural` at the unread-corner arm at `9v1`, `14v1`,
  `16v1`.

## Closed

Built with EMBEDSMOOTH's edge half as one arm (`embedcorner/second-order-arm`;
`injective.rs`: `second_order_edge`, `tied_apart`). Each reads a relative
curvature's per-cell enclosure, its sagitta at tier 3's run (the edge's
run, or the tie's arm) past the band, in a direction tier 3 decided (the
tie's ray and parting).

- **A vertex two faces share alone** (a plane tangent to a hole): the
  witness holds; `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`
  closes with it.
- **The horn** (a zero-angle corner of a plane cap's two arcs): once the
  strut below it is read at second order, every horn cell of the witnesses
  is read by the corner readings already on main. A horn reading was built
  (the other edge's height over the read curve's graph) and measured
  load-bearing on no witness: with it made never to decide, not one of the
  census door's verdicts moved, so it was dropped.

Residue: the lens, `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`
(P0): both its witnesses still refuse.
