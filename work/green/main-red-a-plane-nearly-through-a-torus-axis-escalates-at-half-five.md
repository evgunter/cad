---
id: main-red-a-plane-nearly-through-a-torus-axis-escalates-at-half-five
kind: issue
title: Main red (slow set): a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size escalates pt_axis_in_plane at half 5, tilt 1.5e-10
status: open
opened: 2026-12-02
---


Found by GERM U4d's slow-set run (PR 8019) and confirmed on clean main
at `7e8131eb` (`cargo nextest run -p sweep --profile ci
--ignore-default-filter --test all -E
'test(=a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size::a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size)'`,
ε unset). The branch reads the same.

## What

`crates/sweep/tests/a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size.rs`
(its `unwrap_or_else` at line 54) refuses at half `5`, tilt `1.5e-10`:
`Escalated { decision: Coincidence(TangentLocus, Moot) }` on
`pt_axis_in_plane`, margin `1.06e-9` against the band `(1e-9, 1e-8)`.
The row expects the cut to build at every face size. It is in the slow
set, so the PR gate runs it only for a PR that names it or edits its
file.

## Not yet known

Which merge turned it red; no open row names it.

Signed: (GERM U4d implementer)
