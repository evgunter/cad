---
id: main-red-a-splines-end-past-the-seam-is-held-to-a-fixed-1e-11-at-every-eps
kind: issue
title: Main red (slow set): a spline's end past the seam is held to a fixed 1e-11, and at eps 1e-6 it ends 7.7e-10 past
status: open
opened: 2026-12-24
---

`a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`
(`crates/sweep/tests/germ_sphere_torus_placements.rs:546`) fails at ε 1e-6:

> FaceKey(2v3): [(-7.735811669631559e-10, 0.0140..), (1.4976.., 1.5709..)]
> read [(0.0, 0.0140..), (1.4976.., 1.5709..)]

The extent is read at the seam, as the row asks. What fails is the row's own
bound on how far past the seam the stored end was: `now - was < 1e-11`, a
number that does not follow ε. At ε 1e-6 the end is 7.7e-10 past.

It has been red at this ε since it was written: a probe of the row alone at
the merge that added it, PR 10207 (`99f141d992`), fails with the same numbers
(run 51566425195). The nightly of 2026-12-24 (run 51517239357, at
`b5f71c32d3`) fails it at ε 1e-6 and passes it at the default. The row stands
down at 1e-12.

Done when the bound is stated in the run's own tolerance, or the row says why
a fixed one is right and is held to the ε it holds at.
