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

## 2026-12-23: three tests that will refuse on the at-rest gate (EMBEDGATE)

The gate (`embedgate/gate`) asks the embedding question of every finished
body, and three tests whose bodies have this form refuse there: two holes
of one plate tangent along a ruling, the crescents beside it material,
built as each wall's own π seam plus one edge–edge record. The question
reads the record as one shared edge, finds no class kept across it, and
splits to its pair budget. EMBEDGATE adds no reading for it: one would
certify edges that D1 tier 3 (Ev's PR 5395) says are the wrong ones. They
come free when the op builds the two cusp edges
(`a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`).
The tests are the census's KISS-VOID cause
(`probes/landing-census/reds.tsv` on `embedgate/landing-census`).
