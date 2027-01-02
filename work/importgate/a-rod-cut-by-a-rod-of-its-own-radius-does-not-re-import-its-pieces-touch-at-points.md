---
id: a-rod-cut-by-a-rod-of-its-own-radius-does-not-re-import-its-pieces-touch-at-points
kind: issue
title: A rod cut by a rod of its own radius does not come back from our own STEP file: its two pieces touch at two points, and import records no contact
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P1
cost: M
---

Found by `importgate/marched-results` (2026-12-26). A rod of radius 0.5 less
another of radius 0.5 through its middle, at 90 or at 45 degrees, exported and
read back in one process, at ε 1e-9 and 1e-6. The union and the intersection
come back.

The two sections are ellipses that cross at two points, and the two halves
that are left touch there. The native body holds the touches as its contact
records. The file cannot state one, and import refuses at its at-rest gate:

> the assembled body is a body the kernel's shared at-rest validation gate
> refuses (5 verdicts): two vertices at one position at (3.06e-17, -2.86e-18,
> -0.5000000000000001) is an unrecorded contact. Recourse: move the geometry
> so the faces clearly touch or clearly part

The touch is clear, so the recourse does not help. `[tolerance.boundary]`
promises that the export of a finished body imports.

The gate and its missing record are those of
`dm1s-touching-instances-refuse-at-the-aggregate-gate-unrecorded`, where the
touching bodies are parts that others drew. This one is a single result of ours.

## Done when

The body comes back with its contacts recorded, or the export says that it
cannot state them. Held by a row in `crates/step-import/tests`.

## Closed

It comes back at 90 and 45 degrees at every ε row, as its two pieces. Import now takes a
file's solids as the operands of a `⊔` and refuses nothing for how two of them meet
(744c7be1784). It does not record the two touches: the census cannot decide them, and
`StepImport::Solid`'s `findings` say so, each between the two pieces. Held by
`a_rod_cut_by_a_rod_of_its_own_radius_comes_back`
(`crates/step-import/tests/rods_of_nearly_one_radius_read_back.rs`), and by
`round_solids_that_touch_come_back_with_the_touch_reported`.

Our own subtraction records no touch on these bodies either
(`records().rows()` is empty). It does where both rods have a seam at the touch.
