---
id: no-negative-body-row-reaches-a-run-read-twice-too-long
kind: issue
title: no negative body row goes red when tier 3's kept run is read twice too long, so a far-run reading that certifies too much is caught by no body
status: closed
opened: 2026-12-05
closed: 2026-12-24
pr: 8537
priority: P2
cost: H
---



## Finding

Found by EMBED's lane `embed/conic-run` (2026-12-05). That unit
tightened tier 3's kept far run (`geom_brep::BoundaryStations::run_from`)
and owed a negative body row that goes red when the run is read too
long. Mutant: `run_from`'s fold times 2 (every kept run doubled), on
the unit's tree.

- `split_section_rings::a_block_through_a_seam_corners_section_face_beside_its_arc_reads_its_crossing`
  (a block grafted through the section face and the wall beside an
  ellipse arc they share) reads `Crosses` at both scalars with the
  mutant as without: the crossing is a pair of the block's faces with
  the section face, found by its own witness, and never asks the
  departure lever beside the arc.
- Every fast-set row of `self_intersection_proves_injectivity`,
  `split_section_rings` and `band_planar_oblique_fillet` (81 rows,
  the `ci` profile) passes under the mutant.

So the run's upper side (a lever past the run certifies a body whose
faces beside what they share lie within the band) is held by unit
rows alone (`extent::tests::a_strip_of_a_long_ellipse_runs_under_its_true_run`,
`a_face_beside_a_spline_runs_under_its_true_run`,
`a_run_from_an_ellipse_stays_under_the_faces_true_run`), not by any body.

## What a fix needs

A body whose two faces beside a shared edge part at a rate that,
levered at the true run, stays within the band (`rate × run < K·ε`),
and levered at twice it passes: a narrow face that is not wholly
within the band of the other but is by less than a factor of two (the
"flat strip" of PR 7456, with its width set from ε at run time so it
holds at every ε row). It is ambiguous, so the door answers a refusal;
red if it answers `Embedded`. Hard because the shape has to be built
through doors that accept it at every ε.

## The review's attempt (2026-12-06)

The review of `embed/conic-run` (PR 8394) built the shape above: a
sliver beside an ellipse's minor vertex, its width from `10⁻²` down to
`10⁻⁸`. It is `Embedded` down to `6·10⁻⁸` and `Budget(Pairs)` from
`5·10⁻⁸`, at every run scale from `×0.5` to `×1000`: the threshold does
not move with the run, so the pair budget decides it and not the
lever. The unit was ruled to land without such a body; the unit behind
`embed/near-run`, which reads the far side through the question's own
reader, owes it.

## Parked (2026-12-24, tracker clean-up)

On `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`: it takes out the kept run that this row wants a body to guard. Read this row again when that lands, and close it if nothing is left of it.

## Closed (2026-12-24)

No verdict stands on the run, so no reading of it can certify too much. The
strip within the band that this row wanted a body for is refused by the
asks, by name, and the mutant "the asks off, the length still out" turns
their body rows red.
