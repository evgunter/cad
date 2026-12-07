---
id: a-material-crescent-tangent-line-builds-two-coincident-cusp-edges
kind: issue
title: A material-crescent pinch along a tangent line builds two coincident cusp edges, and the carry re-pairs a line whose crescent side flips
status: open
opened: 2026-10-20
priority: P2
cost: H
refs: [revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet]
---


Ev's decision on the pinch fork (`[ev]` PR 5395, 2026-10-20): where
four sheets continue through a tangent line and the crescents beside
it are material, the line carries two coincident cusp edges, wedge 0,
one per cusp, and no face–face record (`crates/topo/README.md`, D1
tier 3 and C7). The void crescent and every point touch stay records.

## What

Nothing builds this form today. Plate ∖ a rod tangent to its face from
inside mints a face–face row at the glue decision
(`verify_declared_contacts`, `crates/topo/src/boolean/mod.rs:6265`,
into `ReductionContacts::ff`, `mod.rs:809`) and leaves the plate face
and the bore wall whole through the line
(`a-bore-tangent-to-a-plates-face-mints-a-face-face-record-the-census-contradicts`).

## Owed

1. **The op.** Where the glue decides a tangency through both faces'
   interiors and the crescent beside it reads material, ∖ (and any op
   whose result keeps the material on both sides) cuts the line: the
   bore wall split along its ruling, the plane face carrying the two
   cusp edges as a zero-area ring where the line ends inside it, or a
   slit of its loop where the line reaches its boundary. No face–face
   row. The two edges each classify at tier 3 as wedge 0 on their jet.
2. **The carry.** A carried face–face record whose crescent reads
   material on the result (the mould, `box ∖ bridged rod`, measured in
   round 3: v = 107.466, the record carried, 3′ refusing on the
   crescent) is cut into the two cusp edges at its locus; a pair of
   cusp edges whose crescent turns void (the reverse mould) is sewn
   back into faces running through, plus a record. This is the
   complement re-pairing D1 tier 3 owes at any line four sheets meet
   on; TOPO's `revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet`
   is the same re-pairing at `revert`.
3. **The through-bore slot.** A through-bore slotted underneath, far
   from the line, leaves two solids joined only along it; with the
   edges already present, the sort only re-sorts. Pin it.

The interim refusal is
`a-material-crescent-face-face-record-refuses-typed-at-the-op-and-the-carry`;
the side check over the two coincident edges is RESTREAD's
`census-passes-a-face-inside-an-edges-material-wedge`.

## 2026-10-21: tier 3′ refuses two coincident cusp edges undecided (RESTREAD, `restread/coincident-wedges`)

Tier 3′ now reads the wedges of two line edges overlapping on one line
(`census.rs` `ee_overlap_sides`, through `census::line_wedges`). A
cusp edge's two sheets meet at a zero angle, which `line_wedges` reads
as `WedgeRefusal::Unread(_, TouchUnread::Degenerate)` and the census refuses as
`CoincidentWedgesOverlapUndecided { why: TouchUnread::Degenerate }`.
So the body this row builds refuses at tier 3′ until the reading takes
a cusp's side at second order (sectors 0 and 2π, the restread row's
"Evidence: the tangent pinch"). No shipped body carries two coincident
cusp edges today (topo and sweep, slow set included, at the default ε
and 1e-12). The builder owes that reading in `ee_overlap_sides`, or a
second-order arm in `line_wedges`.

Moved from `work/contacthold/` to `work/tang/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## 2026-11-30 — the vertex-free kiss reaches this form (tang/glued-locus-touch)

With the crossing layer reading a touch on a glued line (`reduce.rs` `touch_on_glued_locus`), the vertex-free cylinder through a holed plate builds every op but this row's: the plate less the cylinder (the hole outside the wall) and the common part (the hole inside), in both orders, at rest and turned, at three ε. Each refuses `CarryRefused { row: Found, refusal: Unread }` on the two walls' face–face record, where the same pose with one rim's vertex on the ruling refuses `EdgeInFace { gap: Tangent }` and with both walls' struts on the ruling builds (the coincident edges are the operands' own). A plate against a brick tangent to its hole's wall, the hole's vertices off the ruling, refuses the same way at `plate ∖ brick` (measured, not pinned). The cylinder poses are pinned as refusing in `sweep/tests/a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs`; that pin turns when this row builds.

The same reading reaches this form in four more poses, re-pinned there. A disc round a rod tangent inside it, the rod through both caps (`a_disc_round_a_rod_tangent_inside_answers_every_op_but_its_crescent`), and the internal kiss of `wedge_end_doors::a_boolean_that_would_kiss_a_curved_face_refuses_typed_at_the_op` refuse `CarryRefused` at disc ∖ rod. A bar whose face is tangent to a pipe's wall (`verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`) refuses `CarryRefused` at bar ∖ pipe. The nested disc with coplanar caps (`face_face_touch::a_nested_disc_with_its_vertices_off_the_line_answers_but_its_crescent`) does not refuse: `A ∖ B` builds at its closed form, tier 3 valid, carrying the walls' face–face record, and tier 3′ contradicts it (`ContactContradicted`, the `Overlap` row). That is the plate-less-rod defect this row's *What* names, reached by one more pose, where main refused `CurvedPierceUnsupported` at the crossing layer.

## 2026-12-01 — after PR 7936's reviews

The nested disc with coplanar caps no longer ships. Main's
record-reading finish refuses it at the result gate,
`ResultInvalid { ContactContradicted }` (the `Overlap` row). So does a
disc `r = 0.8` inside a disc `r = 2`, tangent over part of its height, at
rest and turned (`a_material_crescent_the_reading_reaches_refuses_typed`).
A crescent across a divided wall still refuses `CarryRefused` first.
Every material-crescent pose the vertex-free reading reaches refuses
typed; none builds.

## 2026-12-01 — the circle reaches the same refusal (`tang/circle-locus-arm`)

The coaxial kisses along a circle now glue, and their material
crescents meet this row's form along a closed locus: a unit ball inside
a unit rod, rod less ball, and a torus sunk in a slab, slab less torus,
each refuse at the finish on the walls' face–face record
(`ResultInvalid { ContactContradicted }`, the tangent table's `Overlap`
row), at rest and turned, at ε default, 1e-6 and 1e-12
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`). C7 and tier 3
owe two coincident cusp edges along the circle, cutting the face they
lie in in two (no ring, no slit). Whoever builds the line form builds
the closed one beside it.

## 2026-12-07 — an aligned crescent ships its ∩ pinched on two seams (SPLICE, `splice/sense-free-coplanar-overlap`)

With coplanar sectors read overlapping off their rims' walls whatever the faces' senses, the boss `r = 0.3` beside a plate `z ∈ [0, 0.5]` holed by `r = 0.1` about `(0.2, 0)` (`a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`, aligned) builds `A ∩ B` and `B ∩ A`, the crescent prism, at the closed form `0.04π`, `OK SOUND` (tier 2, tier 3′, the certificate), in both rim forms. Census `[1, 4, 0, 6, 2]` one-segment, `[1, 6, 0, 12, 6]` two-arc. Along the tangent ruling the body carries each wall's own seam edge, not the two cusp edges D1 tier 3 asks for, and tier 3′ passes it; the mesher welds the two seams into one edge four triangles use (`NonManifoldEdge { count: 4 }`, both ends on the ruling). Pinned there as it stands; the row turns when the cusp form is built. `review_4831_probes::p1_a_bore_inside_a_disc_touching_its_wall`'s `A ∩ B` (disc less a bore tangent inside it, caps aligned) is the same shape and builds at its closed form `3π`.
