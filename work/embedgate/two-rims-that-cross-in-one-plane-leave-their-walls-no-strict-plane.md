---
id: two-rims-that-cross-in-one-plane-leave-their-walls-no-strict-plane
kind: issue
title: Two walls on opposite sides of one plane whose rims cross in it at the vertex they share are parted by no separator that touches each at the vertex alone
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 11 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Test:** `crates/sweep/tests/rest_zip_admission.rs`,
`the_tangent_site_keeps_building_pure_contacts`, the pose `rounded slab`, 6
pairs.

Two upright cylinder walls, one below `z = 1` and one above it, have arcs in
that plane that cross at 16.8° at the shared vertex. Each corner is 180°, so a
plane that parts the walls has to hold both rims' tangents: it is `z = 1`,
which holds both rims whole.

## Next

The ruling (2026-12-23): the curved separator that is strict on both. One
exists: `z = 1` bent up along one rim's directions and down along the other's,
which the angle between them leaves room for, so each wall leaves it at order
two along its rim and order one across it. Must refuse: rims that cross with
the walls exchanged, and an angle so small that no bend past the band fits.
