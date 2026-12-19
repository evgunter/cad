---
id: a-plane-corner-is-read-whatever-the-pair-shares
kind: unit
title: A plane face's corner reading is chosen by the face and the cell, not by what the pair shares; the shared cells only name the zero (a vertex shared alone, the distance path)
status: closed
closed: 2026-12-14
opened: 2026-12-12
priority: P1
cost: M
pr: 9076
branch: embedcorner/corner-unshared
---


## Where it comes from

This is the outcome of the line–arc junction design fork (2026-12-12; three designers, agreed in round 1; record on `analysis/design-fork/a-line-arc-junction-on-a-plane`).

**The principle:** where a face lies near a vertex is a fact of the face and the cell. Only the zero, the part of the boundary the separator must vanish on, belongs to the pair.

**What main does instead:** it picks the corner reading by what the pair shares:
- `corner_of` returns `None` when nothing is shared and the vertex is not shared alone;
- `reading_in` at `OnShared::Alone` reads only two conics (`alone_run`);
- `plane_part_corners` calls `present_plane(piece, &[], &[])`.

So a line and an arc at a vertex shared alone get no reading (forms 2 and 3 of `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`), and neither does the distance path.

## The unit

1. Choose the edge to read from geometrically: the one the other bends onto, decided at its order of contact.
2. Derive the zero from how the shared cells meet that region:
   - `Side` where the line is shared;
   - `Through(v)` or `Point(v)` where the vertex is shared alone;
   - none on the distance path.

Stack it on `embed/corner-order-up`: it edits `corner_of` and `reading_in`, which that branch edits too.

**Out of scope:** cutting the distance-path part by the arc as well (the meet of the edges' face sides). That waits for a measured witness after this unit.

**Witnesses:**
- forms 2 and 3 on `a_box_along_an_inflection_ruling` (about 40 asks);
- `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`, which no one has re-measured on main. Re-measure it here, and close or re-title `a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path` by what it shows.

Forms 2 and 3 may still not part once presented. The edge-into-corner question (a tier 3 fact or not) is Ev's, and waits on `embedcorner/crosses-trace`.

## Closed

2026-12-14, by PR 9076 (`0d6a635923`), merged after 9069. A plane
corner is read whatever the pair shares; what is shared names only the
zero. The seam with 9069's horn is pinned by
`injective::lens_reading_rows::a_horn_off_a_shared_line_is_read_from_its_tie_its_zero_named_by_the_share`.
Census `injective.rs` 366/142; `injective::`, `tied_vertex` and `tier3`
pass 727/727 at the default ε and at 1e-6.
