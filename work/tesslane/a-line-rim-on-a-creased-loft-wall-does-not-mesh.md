---
id: a-line-rim-on-a-creased-loft-wall-does-not-mesh
kind: issue
title: A line rim on a loft wall creased by another section's sub-arcs does not mesh: its chord points straddle the crease
status: closed
opened: 2026-11-04
closed: 2026-12-05
priority: P0
cost: E
---


Filed by the PCERT main-reds lane (`pcert/main-reds-e2-e5`).

## Measured

A degree-1 loft of a square whose +x side has bulges `[0, 1, 0]` at
z = `[0, 1, 2]` builds and is at rest, but `mesh::tessellate` (δ 1e-3)
refuses it:

    UnsupportedCurve { edge: EdgeKey(2v1), note: "trimmed NURBS face
    boundary crosses a C⁰ crease of the face between two chord points —
    only an arc rim's chord schedule lands on the crease it crosses" }

Edge `2v1` is section 0's bulge-0 side, a line rim whose image is an
`IsoLine` (`p0 = (0, 0)`, `pl = (0.5, 0)`) on the slab wall's row
`v = 0`. The wall's `u` carries the semicircle's sub-arc joint as a C⁰
crease, and the line's chord points (uniform in its parameter) straddle
it. The refusal is in `mesh::trimmed`, at the crease check in the
boundary walk. `crate::chords` places a point on a crease only for an
`IsoArc` image.

The loft `[0, 1, 0.3, 0]`, which builds at degree 1 since the same lane
let a refined arc rim be read, meets the same refusal. It is the third
case of `sweep degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts`,
which therefore meshes only its first case.

## Fix

An `IsoLine` image across a crease needs a chord point at the crease:
the line's parameter where its affine `u` channel meets the crease's
`u`. That is exact for an iso line, as the arc rim's joint is for its
map.

## It depends on δ (PR 6528's review, 2026-11-04)

Whether a line rim's chord points straddle a crease depends on the
chord count, so the refusal comes and goes with δ. Measured on the
three degree-1 lofts of
`sweep degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts`
(✓ meshes, ✗ refuses as above):

| bulges | δ 1e-3 | δ 2e-3 | δ 5e-3 |
|---|---|---|---|
| `[1, 0.2, 1]` (no line rim) | ✓ | ✓ | not measured |
| `[1, 0.2, 0, 0.7, 1]` | ✓ | ✗ | ✗ |
| `[0, 1, 0.3, 0]` | ✗ | ✓ | ✗ |

A body that meshes at one δ and refuses at a neighbouring one is the
crease gap, not the body. The row meshes its first case only.

- 2026-11-14 — moved from TESS to TESSLANE by `git mv` when TESS and TESSSIZE merged into their successor TESSLANE (`docs/doc-ledger/tess-and-tesssize-leave-the-tracker.md`), id and body unchanged.

## The crease is gone (2026-11-22, LATHE `lathe/skin-sub-arc-walls`)

The loft now cuts the wall at every section's sub-arc joint, and each
section's line at the same joint. No line rim crosses a crease. All
three cases of
`sweep degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts`
now mesh to their integrated volume at δ 1e-3, 2e-3 and 5e-3. Measured
error runs from 2.2e-6 relative at 1e-3 to 8.4e-6 at 5e-3. The test
meshes every case at all three δ, so both cases pinned on this row are
unpinned.
- 2026-11-23 — (LATHE orchestrator) Its trigger fired: PR 7478 closed `the-skin-cuts-an-arc-wall-at-each-sub-arc-joint`, so this row is open again. That PR says all three cases of `degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts` mesh at δ 1e-3, 2e-3 and 5e-3 with their pins lifted. TESSLANE checks that and closes this row.

## Closed (2026-12-05, TESSLANE, on PR 7573's tracker pass)

Cured on main by PR 7478 (`lathe/skin-sub-arc-walls`, merged 2026-11-24; `0c54076d3b`): the loft cuts a bulge-0 section's line at the arc's sub-arc joints, so no line rim crosses a crease, and `sweep degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts` meshes all three of its cases at δ 1e-3, 2e-3 and 5e-3 to their integrated volumes. Measured on `origin/main` alone (`080fefddfe`): the loft `[0, 1, 0]` at z `[0, 1, 2]` meshes at δ 1e-3, 2e-3 and 5e-3 (`check_mesh` Ok, volume 9.46961, 9.46959, 9.46955), and the loft `[0, 1, 0.3, 0]` meshes at the same δ (13.8947, 13.8947, 13.8947); the row passes there in 21 s.
