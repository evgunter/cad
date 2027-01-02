---
id: a-graze-across-a-stretched-wall-runs-out-of-cells-since-pr-11224
kind: issue
title: A rod grazing a bulged wall across its chart's long way runs out of cells since PR 11224
status: open
opened: 2027-01-02
priority: P2
cost: M
---

A rod that grazes a bulge on a spline wall meets it in one short closed curve. Main
answered it, and since SECT's PR 11224 (`2db5e2c2fe7`, fitted spans) the section
refuses `SsiError::CellBudget { budget: 200000 }`, after two to four times the time.

**Counted** on main `7be8f2974de` against main `86def8c49dd` (2026-12-27), on 1,152
rods at ε 1e-6 and 1e-9: 60 refuse so, against 12, and 27 of the 60 were answered
before, each with the one true loop. In all 27 the rod runs along `x`, across the
wall's long way. At the least ε it was not counted.

**Bisected** on two of the 27, both at 1e-9. Each is answered at
`2db5e2c2fe7^1`, in 5.1 and 9.7 s, and refuses at `2db5e2c2fe7`, in 18.7 and 17.4 s.
The march closes at its first seed in both, so it is not the march. Not traced: which
search spends the cells. A branch on fewer, longer spans has wider tube boxes, which
would leave the accounting beside it more to split.

## The poses

A biquadratic wall, `x` and `y` in `[-1, 1]`, flat but for its middle control point,
`h` up. Its `u` knots, along `y`, are `[0, 1]`, and its `v` knots, along `x`, are
`[0, k]`. The rod has radius `r`, runs along `x`, and stands `depth` into the top of the
bulge. The section is asked as
`crates/geom-brep/tests/a_thin_loop_is_one_branch.rs` asks it. The two bisected:

```
1e-9  k10  h0.4  r0.02  depth 1000 ε
1e-9  k30  h0.1  r0.2   depth 1000 ε
```

Of the rest, 23 are such walls at `k` 3, 10 and 30. The last two are strips, `1/15 m`
across and `2 m` long, with unit knots: 1e-9, `h` 0.02, `r` 0.005, 1000 and 10,000 ε deep.

## Done when

Those two answer again with one closed branch, inside the budget.
