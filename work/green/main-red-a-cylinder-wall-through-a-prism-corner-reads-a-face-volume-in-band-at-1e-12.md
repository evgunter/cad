---
id: main-red-a-cylinder-wall-through-a-prism-corner-reads-a-face-volume-in-band-at-1e-12
kind: issue
title: main is red at eps 1e-12: a cylinder wall through a prism corner's union reads a face's volume in band (VolumeUncomputable)
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-03
pr: 8085
---

Found by SPLICE's `splice/stretch-reading` (PR 8039): its gate runs
`sweep`'s 1e-12 row, where this test is red. The same failure reproduces
with that PR's library changes reverted to its merge base with main
(`0b863d970`), so it is main's.

## What

`sweep`'s
`a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta::a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta`
at `CAD_TOLERANCE_EPS=1e-12`:

    the union builds at eps 0.000000000001: ResultInvalid { findings:
      NotFinished { findings: [VolumeUncomputable { solid: SolidKey(1v1),
      source: Face { face: FaceKey(15v3), source: Escalated { cause:
      Indeterminate { margin: Value(2.813857e-12), band { zero 1e-12,
      escalate 1e-11 }, predicate: "props_chart_junction_closed" } } } }] } }

(`crates/sweep/tests/a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta.rs:118`).
The row it pins (`work/tesslane/the-trimmed-lanes-nu-2-seam-assertion-fires-on-cylinder-booleans-at-a-coarse-delta.md`)
is closed; the default and 1e-6 rows pass.

## Owed

The merge that turned the 1e-12 row red, and the face volume's reading
at that ε fixed or the row re-pinned with its cause.

## Closed

Held (PR 8085, GREEN U27). The test is `test_utils::pinned_red::row` at 1e-12 on `VolumeUncomputable` at `props_chart_junction_closed`, the same face and predicate as TESSLIE's existing row. Probe run 47049820759 read margin 2.813857544654365e-12 on main `d21a7a0eb7`. No twin was filed. The fix stays with `work/tesslane/main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12.md`, which has a dated note and is cited by the pin.
