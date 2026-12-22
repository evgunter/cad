---
id: coincident-edge-and-edge-in-face-wedges-are-read-by-two-readers
kind: issue
title: Tier 3′ reads wedge overlap on a line by two readers: line_wedges for two edges, rest::judge for an edge in a face
status: closed
opened: 2026-10-21
closed: 2026-12-19
priority: P1
cost: M
branch: honeone/one-wedge-reader-on-a-line
pr: 9625
---

Filed by `tier-3-prime-reads-no-side-between-coincident-edges-on-one-line`'s
lane (branch `restread/coincident-wedges`), from that row's evidence
"two readers of wedge overlap on a line".

## What

The census asks one question in two places: whether two materials
meeting along one line overlap there.

- Two coincident line edges: `census.rs` `ee_overlap_sides`, through
  `census::line_wedges`, which reads each edge's wedge from its two
  face normals at one point and tests membership through tier 3's
  pinch-corner reading (`validate::wedge_holds_named`).
- An edge lying in a face of its own solid: `census.rs`
  `edge_in_own_face`, through the touch analysis (`Link::on_edge`,
  `Link::in_face`, `rest::judge`).

Tier 3's own pinch-corner check and the cross-solid touch analysis are
the other two spellings. Two readers of one question can disagree in
band, and each carries its own predicate names into the K stream.

## Owed

One reader for both. Either `rest::judge` over two `Link::on_edge`
links at the shared span's middle, or `line_wedges` taking a face's two
sheets about the line as a wedge. The Boolean gate
(`boolean/ops.rs` `coincident_wedges_disjoint`) moves with whichever
is chosen. Witnesses that must not move:
`crates/topo/tests/a_doubled_line_does_not_revert.rs` and
`crates/topo/tests/a_face_inside_an_edges_wedge_refuses_at_tier_3_prime.rs`.

Moved from RESTREAD to CONTACTHOLD on 2026-11-20, by `git mv`, when RESTREAD merged into CONTACTHOLD: RESTREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/honeone/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Re-banded P4 → P1: two readers of one question is P1 by definition (`work/README.md`, Priority).

## Closed

2026-12-19, branch `honeone/one-wedge-reader-on-a-line` (cross-program
sitting).

**Re-census on main at `0f447bee6`.** The row's two readers had become
four spellings over two readings. The wedge reading (`census::wedge`,
`census::strictly_inside`, names `LINE_WEDGE`) read pass 5's coincident
line edges (`ee_overlap_sides` → `line_wedges`), pass 5′'s curved pairs
(`curved_overlap_sides`, through the same `wedges_overlap_at`), the
Boolean's result gate (`coincident_wedges_disjoint` → `line_wedges`), and
a line edge in a CURVED face of its own solid (`edge_in_curved_face`,
which had already taken "a face's two sheets about the line as a wedge",
with its own wall-side sign `pm_census_ef_curved_wall_side`). The touch
analysis (`rest::judge`, names `LINK_*`) read a line edge in a PLANAR
face of its own solid (`edge_in_own_face`, a ruled wall as its chord).
`edge_in_curved_face` probed only the face's three directions inside the
edge's wedge, never the wedge inside the face's material, so a narrow
wedge hanging into a curved face's material read as a rest. No ratified
clause names the reader (D1 states the principle; the README sentence
listing pass 4 among the `rest` readers was descriptive, written by
`4932c81dbf8` and `357bf400d31`).

**What landed.** The wedge reading is the one first-order reading of
both questions: `edge_in_own_face` reads an edge in a planar or a curved
face of its own solid by `wedge` and `strictly_inside`, the face as the
straight wedge of its tangent plane, a wall behind that plane a crossing
(`pm_census_ef_wall_side`, read for its sign). A wall ON the plane
descends to second order: against a planar face, the touch analysis as
before (`rest::judge`, a ruled wall as `Link::chord_on_edge`); against a
curved face, in band, as before. An edge with a cylinder or cone face
it is a ruling of, lying in a planar face, stays whole on the touch
analysis (the chord reading): the wedge reads such a face by its
tangent levered at the edge's length, which the review found reads a
wall tilted inside `K·z/L < |α| ≤ z/ℓ` the wrong way both ways (a wall
bending back into the face passed, one bending off it refused).
`edge_in_curved_face` is gone; the
curved sweep finds cells and calls `edge_in_own_face`. The gate stays on
`line_wedges`, which is the reading chosen.

**Pinned by.** `census::edge_in_face_agreement::the_wedge_reading_and_the_touch_analysis_agree`
(the old planar site and the new one answer alike on nine bodies: four
rests, three crossings among them a narrow wedge hanging into the face
beside no face probe, two keels);
`a_cylinder_wall_tilted_inside_the_window_reads_by_its_bend` (the
window both ways); `a_narrow_wedge_hanging_aslant_into_a_drum_crosses`
(the curved miss, red on main's reader); the row's two witnesses
(`a_doubled_line_does_not_revert`, `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime`,
20 rows) and `sweep`'s `an_edge_on_a_ruling_lying_in_its_own_face`,
`a_keel_on_a_bores_ruling`, `near_tangent_pierce_poses` (15 rows,
the tangent arc through the second-order rung).

**Sweep.** Readers of "do two materials meeting along one line overlap
there", by the shape `face_outward_normal_at` / `.cross(dir)` / `rest::judge`
/ `rest::meet` / `strictly_inside` in `crates/topo/src`:
`ee_overlap_sides`, `curved_overlap_sides`, `coincident_wedges_disjoint`
(on the reading, unchanged); `edge_in_own_face`, `edge_in_curved_face`
(unified here); arm 2's `TouchSite::EdgeEdge` / `TouchSite::EdgeInFace`
by `rest::meet` (filed:
`arm-twos-line-touches-are-read-by-the-touch-analysis-where-pass-five-reads-the-wedges`);
`boolean/slit.rs` `walls_inside`'s `bool_rider_wall_side`, the same
wall-side sign (evidence added to
`the-census-reads-a-wall-tangent-to-a-curved-face-as-undecided-where-the-parting-reads-its-bend`);
tier 3's pinch-corner check (`validate::wedge_holds_named`, the reading's
own primitive under `PINCH_CORNER` names: a shared home, not a second
reader); the self-touch reading (`rest::one_material`, a point's whole
link, a different question). Blind spot: a reader that tests a side by
a hand-rolled dot product with no `cross` of a normal and a direction
(checked by grepping `.dot(floor` / `sheet.dot(` / `.dot(normal)` in
`census.rs` and `boolean/slit.rs`: only the census's wall-side sign and
the parting's `walls_inside` family, its tangent arms `bend_across` and
`coplanar_wall_inside` included, all named above).
