---
id: a-thin-rod-beside-a-cones-tangency-runs-out-of-ruling-cells-at-the-least-eps
kind: issue
title: A thin rod beside a cone's tangency runs out of ruling cells at the least ε, since PR 10976 landed it
status: closed
opened: 2026-12-30
closed: 2027-01-02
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

## Closed

The ruling no longer runs out of cells: the count grew as `1/√gap`, and the gap is
30 ε, so at the least ε it passed the cap. It grows as the gap's logarithm now
(`a-cones-sweep-runs-out-of-cells-beside-a-tangency` has the cause). The row passes at
1e-6 and 1e-9 as before.

At the least ε the union still refuses, one stage on: the section is two loops, and the
march that traces them does not certify its tube where they pass each other. That is
`work/ssi/a-section-a-hair-off-a-tangency-refuses-its-marchs-tube.md`, and the row is
pinned on it.
