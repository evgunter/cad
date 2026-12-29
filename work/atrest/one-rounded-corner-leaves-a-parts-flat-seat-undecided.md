---
id: one-rounded-corner-leaves-a-parts-flat-seat-undecided
kind: issue
title: A flat face with an arc in its outline, by a rounded corner or a round hole, gives no contact row for a box resting on it, and fourteen findings or more
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: H
refs: [the-census-cannot-record-a-curved-seat-between-two-solids]
---

Found by `msolve/flag-pivot-structural`, run.

**The scene.** A box `2 × 1.5 × 0.5` seated on a plate `4 × 3 × 1`, flush in
front, one of the plate's four upright corners rounded by a fillet of 0.25.
The box is nowhere near that corner
(`crates/editor-core/tests/flag_and_pivot_structural.rs`,
`a_part_split_or_rounded_later_keeps_what_its_flag_states`).

**What the census says.** With the corner square it decides the seat and the
flush walls, two rows, and the check is silent. With it rounded:

- no row for the seat, though both faces are flat and nothing curved is near
  their contact;
- eight `UnrecordedContact`, for the box's corners and edges on the plate's
  top and front edge;
- five `CensusUndecidable` between the plate's flat top and faces of the box
  ("a curved face of one is within reach of the other"), and one between the
  two solids;
- the flush walls' row, as before.

It is loud, so nothing wrong is certified. But a plate with a rounded corner
is an everyday shape, and nobody can seat a part on it quietly.

**Any arc in the flat face's outline does it.** The review of PR 11099 ran a
plate with square corners and one plain round hole away from the box: no row
for the seat, and fifteen findings.

**Where the seat is lost** (run, with a print in `opposed_area`; lines at
`dd7937760`). `opposed_area` (`crates/topo/src/census.rs:9742`) asks the
region door for the shared area in both orders, and both refuse the plate's
top as `NonPlanarTrim`: the fillet's arc is in its boundary, and
`pcurve_entry` (`crates/topo/src/chart_region.rs:2925`) reads straight chart
segments alone. The refusal is dropped, `face_interiors_meet` then answers
`Ok(true)`, and the caller does nothing with the `OpposedArea::Meeting` that
makes (`census.rs:9268`). No contact is recorded, so the sweeps report the
box's corners and edges.

**Why the flat top counts as curved.** `backstop_face_proximity` skips a pair
only where both faces are planar and line-bounded (`census.rs:14015`), and an
arc bounds this one, so it is raised as `CurvedWithinReach` (`:14126`).

A rest cannot simply be recorded on `Meeting`: inside the band that answer is
no certificate (`an-in-band-lens-reads-as-shared-interior`).

It is wider than `the-census-cannot-record-a-curved-seat-between-two-solids`,
whose contact is itself curved. That row's bolt (its 2026-12-25 note) is the
two together.

## Closed 2026-12-26: main records the seat

On main at `a3c1da3fa4f` this row's scene is silent, with the seat and the
flush walls on record, for a corner rounded by 0.05 and by 0.25 and for a round
hole away from the box. A block over the rounded corner, one wholly over a hole
and a round post on the plate are recorded too. By their descriptions it is PR
11106 (a rest is recorded where its area is not read) and PR 11219 (a wall that
stands on the plane is cleared by its heights) that did it; it was not bisected.

What is left is filed: `a-seat-that-meets-a-rounded-corner-or-crosses-a-hole-is-undecided`
and `a-part-beside-a-plate-with-an-arc-in-its-outline-is-undecided`.
