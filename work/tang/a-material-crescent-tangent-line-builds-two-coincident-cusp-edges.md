---
id: a-material-crescent-tangent-line-builds-two-coincident-cusp-edges
kind: issue
title: A material-crescent pinch along a tangent line builds two coincident cusp edges, and the carry re-pairs a line whose crescent side flips
status: open
opened: 2026-10-20
priority: P1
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

## 2026-12-07 — two more poses in the seam form (SPLICE, PR 8706)

The aligned boss beside a holed plate and the bore inside a disc with aligned caps now build their ∩ in the seam form TANG's `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material` tracks: each operand's own edge on the tangent line plus an edge–edge record, its crescents material. They are pinned there as witnesses.

## 2026-12-23: the split owes the same form (LEVER, `[ev]` PR 9905)

A plane tangent to a round hole's wall, or to a conical socket's, leaves
this form on the piece that holds the hole: material in both crescents,
the wall running on through the line. The split refuses it as
`SplitReduceError::KnifeEdge` or `SplitFinishError::KnifeEdge`
(`crates/topo/src/splitting/mod.rs`, "a split has no declaration channel,
so it refuses every such edge"), and that reason is out of date: a
tangency decided from values is recorded and linted. Ev, on PR 9905:
"aren't knife edges generally allowed?" Where the wall ends on the line,
as at an ogee's joint, there is one crescent and one cusp edge.
Pinned as refusing in `crates/sweep/tests/split_tangent_edge_curved.rs`
(`a_concave_graze_of_a_round_hole_refuses`, `…_a_revolved_hole_…`,
`…_a_filleted_hole_…`, `…_a_cove_…`, and for the one crescent
`a_concave_wall_beside_a_convex_one_refuses_its_knife_edge`). `plane_section` meets the same line
(`SectionError::KnifeEdge`): its region list would hold two regions
touching along it, or one, and which is not decided.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  the form is decided, and today a rod tangent to a plate's face from
  inside mints a record that the census contradicts, and splits refuse.

## 2026-12-24: a bar with one arc for a side (SECTARMS)

A bar over `y ∈ [−1.4, 1.4]`, its outline in `x, z` a rectangle with one side
an arc bowed inward (from `x = 1` at z = 0 and 2 to `x = 0.6` at z = 1), in
common with a box whose face is `x = 0.6`, refuses `CarryRefused { row: Found,
refusal: Unread }`, and builds for the bar less the box and for the union.
The same with the face within 0.3 ε of 0.6. It is the common part of this
row's *Owed* 1, with a plane and a cylinder wall.

## 2026-12-24: the embedding gate refuses 21 of these results until this is built (EMBEDGATE)

`sweep::all a_cylinder_through_a_hole_tangent_to_its_wall`: a cylinder through a plate whose hole is tangent to its wall along a
ruling. The op that keeps both walls (plate ∖ cylinder with the hole
outside the wall, cylinder ∩ plate in both orders with it inside) builds the
seam form on main, in 21 bodies: both rims' vertices on the ruling, and both
rims in two arcs. Each of the 21 was read (gate `f93dd9f94a`, the embedding
question off): two edges on the ruling, each between one wall and itself or
its other half, one edge–edge record of the two, and no edge between the two
walls. Beside the ruling the material fills the space between the walls, on
both sides.

| both rims | hole | op | bodies |
|---|---|---|---|
| a vertex each on the ruling | outside the wall | plate ∖ cylinder | r = 0.1, 0.15, 0.1 turned, 0.1 beside two more holes |
| a vertex each on the ruling | inside | cylinder ∩ plate, both orders | the same four, twice |
| two arcs | outside | plate ∖ cylinder | r = 0.1, 0.15, 0.1 beside two more holes |
| two arcs | inside | cylinder ∩ plate, both orders | the same three, twice |

The at-rest gate asks the embedding question, and refuses all 21,
`SecondOrder`, at the name the record gives the two seams. The tests hold each
body at that refusal, and its form on the ruling as it is (`two_seams`), so
this fix turns them. Until then these poses, which main answers with the wrong
form, answer with a refusal: the reason this stays P1.
