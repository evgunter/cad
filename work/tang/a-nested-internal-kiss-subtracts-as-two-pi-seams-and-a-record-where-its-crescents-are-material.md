---
id: a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material
kind: issue
title: A nested internal kiss with both rims' vertices on the line subtracts as each operand's own π seam plus an edge–edge record, though its crescents are material, and tiers 3 and 3′ pass it
status: open
opened: 2026-11-29
priority: P2
cost: M
---


Found by the re-read of `declared-cusps-second-order-wedge-arm` against
main `20dc54cd70` (2026-11-29), measured with a throwaway probe beside
`crates/sweep/tests/wedge_end_doors.rs` at the default ε.

## The pose

`wedge_end_doors::a_nested_aligned_touch_answers_every_op`'s fat disc
(`(0, 0) r 2`) less its thin disc (`(1, 0) r 1`), both over
`z ∈ [0, 1]`, tangent along the ruling `x = 2, y = 0`. Both circles are
two arcs with a vertex at `(2, 0)`, so both walls already have an edge
on the line.

## What it builds

`fat ∖ thin` returns a body of volume 3π that `validate_geometric` and
`validate_pseudomanifold` (with the op's own records) both pass. On the
line it carries two coincident edges:

- `EdgeKey(3v1)`, between the fat wall's two faces (r 2 | r 2), marked
  `SmoothUnderdetermined`;
- `EdgeKey(7v7)`, between the thin wall's two faces (r 1 | r 1), marked
  the same;

and one edge–edge record of the two, citing the glue's two tangency
decisions. That is C7's touch-only pairing (each operand keeps its own
edge, and the touch is recorded), which `crates/topo/README.md` gives to
a pinch whose crescents are void.

## Why it is wrong

The crescents beside this line are material: `(1.9, 0.6)` is in the fat
disc and outside the thin one. Tier 3 (`crates/topo/README.md`, the
material-wedge paragraph, Ev's `[ev]` PR 5395) makes each material
sector between two consecutive sheets one edge, and requires that no
face passes through an edge's material wedge. So the line owes two
coincident cusp edges, fat-upper | thin-upper and fat-lower | thin-lower,
wedge 0, with no record. In the shipped body the thin wall's faces run
through the material wedge of the fat edge.

Point set and volume are right. The topology is the void-crescent form
on a material crescent.

## Where to look

- **The validator gap.** `census.rs` `ee_overlap_sides` reads the two
  edges' material wedges through `line_wedges` at first order. A π seam's
  wedge is a half-plane there, and the two half-planes are opposite
  (fat interior on −x, thin exterior on +x), so it reads them as
  disjoint. Whether they are disjoint is a second-order fact, the
  crescent's side, which the reading never takes.
  `sweep_edge_in_curved_face` does not reach this case because the thin
  faces end on the line rather than running through it.
- **The op.** The glue door (`boolean/glue.rs` `decided_glue`) glues the
  walls `Tangent`, and the routing then takes the touch-only arm for an
  op whose result keeps material on both sides. That routing is
  `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`'s
  item 1. In this pose there is no line to cut, only a pairing to choose.
- **Pose dependence.** The same pair posed with no vertex on the line
  (fat `(0, 2) r 2`, thin `(0, 1) r 1`, flush or protruding) no longer
  refuses at the crossing layer: PR 7936 reads the rims' touches off the
  glued line. Its union, common part and thin ∖ fat build at their
  closed forms with no record, and fat ∖ thin, the material crescent,
  refuses typed: `CarryRefused` where the thin disc protrudes and the
  join divides its wall, and the result gate's `ContactContradicted`
  (the `Overlap` row) where the caps are flush
  (`sweep/tests/face_face_touch.rs`
  `a_nested_disc_with_its_vertices_off_the_line_answers_but_its_crescent`).

## Owed

Until the cusp-edge form is built, the census should refuse this body
and the op should refuse typed (the interim pattern of
`a-material-crescent-face-face-record-refuses-typed-at-the-op-and-the-carry`,
here for an edge–edge record). The pin
`a_nested_aligned_touch_answers_every_op` asserts tier 3 alone on the
`fat ∖ thin` row, so it goes red, correctly, when the census learns the
second-order side.

## Evidence: the embedding question reads it `Crosses` (EMBEDCORNER, 2026-12-03)

EMBEDCORNER's second-order spike (`measure/second-order-spike.md` on
`embedcorner/second-order-spike`, `d05bbd1aea`, item 5) put the census door
(`TMP_GATE`) on `wedge_end_doors::a_nested_aligned_touch_answers_every_op`. It
reads that body's solid `Crosses` at 8.9e-16 between `3v1` and `7v5`. On 6 of
the 8 contacts the shared ray is the tangent ruling, and κ_rel along it is 0.
That is the embedding question's view of this row's invalid crescent.

## 2026-12-07 — two more witnesses (SPLICE, PR 8706)

PR 8706 reads coplanar sectors' overlap off their bounds' walls, whatever the faces' senses (`boolean::sectors::bounds_overlap`). Two poses that refused before now build this row's form, each operand's own edge on the tangent line plus an edge–edge record, though their crescents are material. Both are pinned as they stand, citing this row:

- `sweep` `a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`, aligned (the boss `r = 0.3` beside a plate `z ∈ [0, 0.5]` holed by `r = 0.1` about `(0.2, 0)`), `A ∩ B` and `B ∩ A` in both rim forms. Before, the one-segment form refused `MixedSeam` and the two-arc form `Join(UnpairedLooseEnds { 4 })`. Now the cells are `OK SOUND` at `0.04π`. In the one-segment form the records are `EdgeEdge(2v3, 4v1)` (`A ∩ B`) and `EdgeEdge(6v1, 16v5)` (`B ∩ A`), `2v3`, `4v1` and `6v1` each a wall's own seam (both halves in one face; `16v5` was not read). The mesher welds the two into one edge four triangles use (`NonManifoldEdge { count: 4 }`), pinned as the symptom.
- `sweep` `review_4831_probes::p1_a_bore_inside_a_disc_touching_its_wall`, `A ∩ B` (a disc `r 2` less a bore `r 1` about `(1, 0)`, caps aligned). Before: `REFUSED Join`. Now: `3π`, record `EdgeEdge(3v1, 12v3)`, each operand's own edge on the line.

## 2026-12-28 — leaned posts as round ones (LATHE, PR 10976)

Two discs extruded along one lean, so both walls elliptic: the unit disc over
heights 0 to 2, less a disc of radius 0.5 about `(0.5, 0)` that touches it from
inside where both seams run, over −0.5 to 2.5. The body holds `EdgeKey(3v1)` and
`EdgeKey(7v7)` on the line and one edge–edge record of the two, each operand's own
edge, as in "What it builds". Over 0.6 to 1.4 it does the same, with a vertex–edge
record at each end of the second's. Volumes right. With the touch turned to 0.3, 1,
2 or 4 rad off the seams the subtract refuses: `CarryRefused` over the first
heights, `CuspEdgesMissing` over the second. Pinned as it stands in `sweep`
`two_walls_leaned_one_way_combine::two_leaned_posts_that_touch_combine`.

Tier 3′'s side of the gap is filed as CENSUSREAD's `tier-3-prime-reads-two-coincident-pi-seams-on-a-material-crescent-ruling-as-disjoint`.

## 2026-12-24 — the at-rest gate refuses the first of them (EMBEDGATE)

The aligned `A ∩ B` of `a_boss_over_a_hole_by_pose` is refused by the embedding question at 1e-9, 1e-6 and 1e-12, so the test's pin turns with whatever refuses this body, and the question need not be reached:

- **each rim one segment**: `Budget { Pairs { 65536 } }` between the two walls. All 132 splits sampled at 1e-9 were of this pair, about the one edge the record makes of the two seams, each wall presented with no zero there;
- **each rim two arcs**: `Uncertified { shared: Edge(_), arm: SecondOrder }` between two wall halves. Not traced.
