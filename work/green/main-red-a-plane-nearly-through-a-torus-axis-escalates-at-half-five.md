---
id: main-red-a-plane-nearly-through-a-torus-axis-escalates-at-half-five
kind: issue
title: Main red (slow set): a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size escalates pt_axis_in_plane at half 5, tilt 1.5e-10
status: closed
closed: 2026-12-08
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

## 2026-12-07 — green on PR 8724's head (HELDRECORDS)

PR 8724 (`heldrecords/glued-meet`) turns the row green: the glue door's
coaxial reading (`pt_axis_in_plane`) is now levered over the two faces'
meet rather than the ball holding the half-5 brick's whole face, so
the tilt `1.5e-10` decides the axis in the plane (no tangent circle)
instead of reading in band. Hosted `probe.yml`, sweep `test(/^a_/)`, slow
set, default ε: red on the merge base `e81028c4e` (run 47858122124),
green on head `80cee1446` (run 47858136821). Locally on head, all three
poses build at `Bar::Tier3` (the cut holds no contact record) at the
closed-form volume the row asserts. PR 8724 closes this row. Its twin past the
band (half 30, tilt `5e-10`, built on main) now refuses its pose typed,
pinned as
`a_plane_turned_in_band_off_a_torus_axis_refuses_its_pose`.
