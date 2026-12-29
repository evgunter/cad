---
id: a-cut-whose-ridge-lies-on-a-cylinders-seam-refuses-overlapping-wedges
kind: issue
title: A cut whose ridge lies on a whole cylinder's own seam ruling refuses LineWedges Overlap, as if the material overlapped there
status: open
opened: 2026-12-29
priority: P1
cost: M
---

A cylinder of radius 4 about `y`, −2 to 2, revolved whole, so its wall carries a
seam ruling at (4, `y`, 0). Less a prism over `y` −1 to 1 whose section in `x`–`z`
is (3, −0.5), (4, 0), (3, 0.5): its ridge lies on the seam from inside.

| Operation | is |
|---|---|
| cylinder less prism | `LineWedges { Overlap }` between (4, 1, 0) and (4, −1, 0) |
| cylinder ∩ prism | the prism, volume 1 |
| prism less cylinder | nothing |

The difference should be a body with a cavity that touches the wall along the
seam. No material overlaps there, so the wedges that the check read were likely
paired wrongly. Read, not traced; at ε 1e-9 and 1e-6, on the branch that fills
such a cavity again, and not tried on main before it. With the ridge on any other
ruling the cut refuses `EdgeInFace { CurvedFace }`, for want of a reader.
