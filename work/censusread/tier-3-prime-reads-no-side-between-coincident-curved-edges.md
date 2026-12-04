---
id: tier-3-prime-reads-no-side-between-coincident-curved-edges
kind: issue
title: Tier 3′ certifies coincident curved edges by their bounds and never reads their wedges
status: closed
closed: 2026-12-04
opened: 2026-10-21
priority: P1
cost: M
---


Found by `tier-3-prime-reads-no-side-between-coincident-edges-on-one-line`'s
lane (branch `restread/coincident-wedges`), by reading.

## What

Tier 3′ now reads the material wedges of two coincident line edges
wherever pass 5 certifies their overlap (`census.rs`
`ee_collinear_lane`, `ee_overlap_sides`, through `line_wedges`). Pass
5′ (`census.rs` `sweep_curved_edge_edge`) certifies an overlap of two
curved edges along one curve by its records or a declared face pair
(`Declared::sides_face_backed`) and reads no side. `line_wedges` reads
line edges only (`edge_geo`, over `line_edges`), so it cannot be handed
the pair.

D1 (`crates/topo/README.md` tier 3) has the material sectors about one
curve disjoint as about one line. Two coincident arcs whose wedges
overlap pass tier 3, which reads one edge at a time, and tier 3′.

Known instance: PR 4622's curved keel slit, whose naive revert would
overlap its two arcs' wedges as the line slit's does
(`work/topo/revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet.md`,
"Coincident curved edges are outside both readers"). Unmeasured.

## Owed

Read the two wedges at a point of the shared arc (each edge's two face
sheets square to the curve's tangent there), as `line_wedges` reads a
line's, and refuse an overlap `CoincidentWedgesOverlap` or its
undecided twin. A pinned witness: the curved keel slit's cavity grafted
reversed with no re-pairing
(`topo::test_support::grafted_reverted_unrefused`).

Moved from RESTREAD to CONTACTHOLD on 2026-11-20, by `git mv`, when RESTREAD merged into CONTACTHOLD: RESTREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## Tier 3 now leaves coincident curved ties to this pass (EMBEDCORNER arc-overlap-tie, 2026-12-04)

Tier 3's tied-vertex check (`tied_vertex::settle`) passes two curved
sides that leave a vertex along one ray and curve alike exactly where
pass 5′ reads the two edges overlapping along one curve
(`census::curved_overlap`). From PR 8097 until this change it refused
them `TiedVertexUnread { HigherOrder }`. So every such pair is now
checked by pass 5′ alone: its record, or a declared face pair, and no
side. Two coincident arcs from one vertex whose wedges overlap, with
the pair recorded, would pass both tiers (by reading; not built). A row reaching the pass:
`a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`
(the shared rim, unrecorded there, so tier 3′ refuses it on the
record). Pass 5 reads the sides of two straight sides in the same
position (`ee_overlap_sides`).

## Closed (2026-12-04, EMBEDCORNER `embedcorner/arc-overlap-tie`, PR 8189)

Raised to P1 and taken into PR 8189 by necessity. That PR first let
tier 3 pass two curved sides that curve alike where pass 5′ reads them
as one curve. Its FULL review then built a wrong-side body that
certified `Embedded` with this row open (MAJOR-1): the curved keel's
slit half grafted reversed into a brick, or built by
`subtract(brick, half)`, with its one true record. Main refused that
body only at tier 3's tie, for want of a reading. The PR then dropped
the tier-3 change (orchestrator's sequencing ruling; the tier question
went to Ev), so tier 3 again refuses every coincident curved tie. Pass
5′'s side reading landed regardless: it reads an untied overlap, which
no tier-3 tie stops.

Pass 5′ now reads the sides. Where it certifies an overlap of two
curved edges along one curve (its record, or a confirmed face pair
answering), and no aligned pair holds it, it reads the two edges'
material wedges with `line_wedges`' own wedge test
(`census::curved_overlap_sides` over `wedges_overlap_at`). Each wedge
is read by `wedge` at a point of the run on both interiors, its sheets
square to the carrier's tangent there, levered at the edge's extent.
An overlap refuses `CoincidentWedgesOverlap`, a reading not taken its
undecided twin, as for two lines. The run is read at its meeting and at
each of its ends. Pinned by
`crates/sweep/tests/a_cylinder_and_an_annulus_pinched_along_one_circle.rs`.
A cylinder and an annulus touch along one circle with no shared vertex.
The union reads its two wedges disjoint with its contacts recorded. The
union reverted as a void (`insert_voids`) passes tier 3 and refuses
`CoincidentWedgesOverlap` alone at tier 3′. Also pinned by topo's
`census::curved_edge_edge` rows.
