---
id: a-points-stand-off-read-by-the-vertex-classifier-and-by-the-plane-range-disagree-at-the-band-edge
kind: issue
title: A point's stand-off from the split plane is read two ways that disagree at a band's exact edge: the vertex classifier's offset and the cover's plane range
status: open
opened: 2026-12-19
priority: P3
cost: M
---


Found by the review of PR 9598 (U2a, `oneround/review-split-plane-claims-e3e6c3b7` @ `0318fd795c`, `review/PR-9598/report.md`, MINOR-2), on its plain-body probe. Ruled acceptable for U2a by the ONEROUND orchestrator: it is a set of measure zero, though round inputs land on it.

**What moves.** Ten plain-body poses answered on `c7a0fd77a3` and refuse on U2a's head (`d8cdc14a23`):

| ε | body, pose | base | head |
|---|---|---|---|
| 1e-9 | box 2×3×4, plane through a top corner turned exactly `5ε` per unit about an edge (2 poses) | whole on one side | `SliverSector`, `split_sector_coplanar`, margin `9.99999993922529e-9` |
| 1e-6 | cylinder r 1, plane through its cap at the rim or the seam turned exactly `0.5ε` per unit (8 poses) | whole on one side | `SliverSector`, `split_sector_coplanar`, margin `1.000000000139778e-6` |

In each pose the face's far point stands at exactly `Kε` (`5ε × 2`) or exactly `ε` (`0.5ε × 2`) off the plane. At `4.9ε`, `5.1ε`, `0.45ε` and `0.55ε` per unit both trees agree.

**Why.** One point's stand-off from the split plane is read two ways, and at the band's edge the two land on opposite sides of it:

- the vertex classifier reads the vertex's own offset (`crates/topo/src/splitting/classify.rs:265`, `geom::plane_offset`, decided under `split_vertex_side`), and reads it clear or On;
- the All door reads the face's region against the plane through `Cover::stand_off_range` (`crates/geom/src/cover/readings.rs:270`), which is `range_along(n) − origin·n`. The difference cancels, by about `6e-17` on the box and `1.4e-16` on the cylinder, and the range's end lands across the band's edge the other way.

This cause is read off the two formulas (the review's reading, and mine); neither reading was measured at these points. A first step of the fix is to print both at the ten poses.

Once the vertex is On, rule (a) asks whether the face lies in the plane, and the range says it is in band.

**What would close it.** Read a point's stand-off from a plane one way: the range over a cover of points posed about the plane's origin (`p − origin`, then the dot product), as `plane_offset` reads it. Or have the vertex classifier and the region read the same quantity. Either way the ten poses should agree on both trees.
