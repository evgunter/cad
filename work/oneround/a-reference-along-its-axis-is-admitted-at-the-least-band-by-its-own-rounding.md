---
id: a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding
kind: issue
title: A reference along its axis is admitted at the least band by its own rounding, so the importer's 'a parallel pair states no frame' holds on neither tree
status: closed
opened: 2026-12-11
closed: 2026-12-26
priority: P1
refs: [9007]
cost: M
branch: oneround/reference-along-its-axis
---

The importer decides its frames at `Band::least`, an exact nonzero test
of the reference's part square to the axis. Its contract for
`AXIS2_PLACEMENT_3D` (`crates/step-import/src/entities.rs:618` and `:671`,
`placement_built`: "whose reference direction is not parallel to its axis
(a parallel pair states no frame)") is delivered by neither main nor PR 9006: a reference stated
as a multiple of its axis has a part square to the stored, normalized
axis of its own rounding, nonzero for most axes, and the door admits it.

Measured by PR 9006's review (reference `k·axis`, 20,000 drawn axes per
cell, admitted on main → on PR 9006's head): unit axis, k = 1: 8,700 →
3,492; k = 3: 12,060 → 14,669; six printed digits, k = 1: 11,219 →
13,770; fifteen digits, k = 1: 10,948 → 10,271; one zero component,
k = 1: 8,059 → 1,615. Only an axis whose normalization returns its own
bits refuses `4·axis` on both.

What is admitted differs. On main the seam was `u − a(a·u)`, so an
admitted parallel pair stores no rotation: axis `(1, 1, 1)` against
itself is `Ok` with `u = −w`. On PR 9006's head the seam is `a × (u × a)`
and every admitted frame is a rotation to a few units of roundoff, its
seam drawn from rounding (reported `PlacementReMinted` where the stated
pair does not pass `check_rigid`). Non-parallel pairs are unaffected:
about 630,000 pairs of widths 1e-8 to 1e-15 over the same axis families
decide alike on both trees.

The seven doors that decide this way at `Band::least`, each through a
decided mint (`from_axis_and_reference`, `from_aim_and_reference` or
`gram_schmidt`), cited at the mint's call:

- `entities::placement_built`, `crates/step-import/src/entities.rs:660`;
- `entities::unit_line_direction`, `crates/step-import/src/entities.rs:2771`;
- `recognize::try_plane`, `crates/step-import/src/recognize.rs:391`;
- `recognize::decided_frame`, `crates/step-import/src/recognize.rs:600`;
- the recognized circle, `crates/step-import/src/recognize_curve.rs:652`;
- `adopt::line_frame`, `crates/step-import/src/adopt.rs:610`;
- `snap::snapped_frame`, `crates/step-import/src/snap.rs:895`.

Which twelve numbers state a rigid motion is the question with Ev on
PR 9007; this row waits on it.

**Acceptance**: every `axis * k`, k in `[1, −1, 2, 3, 4, 0.1, π]`, over
drawn unit axes, refuses at `Band::least` through
`from_axis_and_reference` (red on main and on PR 9006's head).

## Closed

A decided mint reads the part square to the axis of a reference that lies
along it in its stored numbers as zero (`RigidMotion::residual`,
`along_as_stored`, `crates/geom-core/src/linalg/rigid_motion.rs`): each
number is opened to the floats either side of it, and the pair is parallel
where the enclosed cross product holds zero. Every door above goes through
it. The acceptance is `a_reference_along_its_axis_is_refused_at_the_least_band`,
and a STEP cylinder with such a placement is
`a_placement_whose_reference_lies_along_a_tilted_axis_refuses`.

A pair printed to 15 digits or fewer whose prints are no multiple of each other
still states a frame: the two directions stand about a unit of the last
digit apart, and the frame they define is the one that the file states.
