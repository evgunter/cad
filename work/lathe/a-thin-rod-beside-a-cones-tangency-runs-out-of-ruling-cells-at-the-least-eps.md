---
id: a-thin-rod-beside-a-cones-tangency-runs-out-of-ruling-cells-at-the-least-eps
kind: issue
title: A thin rod beside a cone's tangency runs out of ruling cells at the least ε, since PR 10976 landed it
status: open
opened: 2026-12-30
priority: P2
cost: M
---


`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`,
`a_thin_rod_beside_the_tangency_builds`, is red at the least ε from **LATHE PR
10976** (merge `97ff94cf10c`), which added it. The union's cone and cylinder
section is not built:

```
∪: GermSectionUnbuilt { a_face: FaceKey(2v1), a_kind: Cone, b_face: FaceKey(3v1), b_kind: Cylinder, why: Refused(Spent(RanOut { allowed: Allowed { cap: Cap { of: Counted { name: "ruling_cells", unit: "cells of the ruling's turn" }, size: 32769 }, factor: None }, spent: 32770 })) }
```

It fails the same way at that merge and on main `6355d31ecc2` (2026-12-29), in a
release build. It passes at 1e-6 and 1e-9.

GREEN (lane C, round 16) pinned it at the least ε on `GermSectionUnbuilt` and
`ruling_cells`.

## Done when

The thin rod builds every op at the least ε, or the row says why the ruling needs
more than its cap of cells there, and the pin comes off.
