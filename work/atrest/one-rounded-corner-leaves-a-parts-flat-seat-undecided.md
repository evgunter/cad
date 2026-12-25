---
id: one-rounded-corner-leaves-a-parts-flat-seat-undecided
kind: issue
title: A plate with one rounded corner gives no contact row for a box resting on it, and fourteen could-not-look findings
status: open
opened: 2026-12-25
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
- five `CensusUndecidable` between the fillet's face and faces of the box ("a
  curved face of one is within reach of the other"), and one between the two
  solids;
- the flush walls' row, as before.

It is loud, so nothing wrong is certified. But a plate with a rounded corner
is an everyday shape, and nobody can seat a part on it quietly. The seat's
face pair has an arc in one boundary, which may be why it is not read;
that was not run down.

It is wider than `the-census-cannot-record-a-curved-seat-between-two-solids`,
whose contact is itself curved. That row's bolt (its 2026-12-25 note) is the
two together.
