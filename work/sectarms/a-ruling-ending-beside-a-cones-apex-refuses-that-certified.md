---
id: a-ruling-ending-beside-a-cones-apex-refuses-that-certified
kind: issue
title: A ruling whose end stands 0.9 ε beside a cone's apex refuses at the edge door, and certified before
status: open
opened: 2026-12-24
priority: P1
cost: M
---

An edge along a cone's ruling into its apex, on a plane through the axis,
whose last control point stands 0.9 ε off the plane, certified at
`EdgeCurve::certify` and now refuses there, `AnalyticRung3(KernelLimit)`.
The section's own certificate (`ssi::certify_rung3`) still takes it.

**The pose.** The 45° cone about `z` from the origin and the plane
`x = 0`, both turned by 0.7 rad about `(1, 2, 3)` and moved by
`(0.3, -0.2, 0.1)`. The carrier is of degree 1 with weights one, along the
ruling `(0, 1, 1)/√2` from 0.2 m out to the apex, with breaks at
`0.2 / 2^k` for `k` = 0 to 14 and then at 0, over the parameters 0 to 1.
Its last control point alone is moved by 0.9 ε along local `x`. The edge is
described as the section of the pair, its witness the carrier at 0.5, its
ends the carrier's own.

| ε | the edge's certificate | the bound it stops at |
|---|---|---|
| 1e-6 | certifies | |
| 1e-9 | refuses | 1.1538853763209634e-9 m |
| 1e-12 | refuses | 1.1539167405429112e-12 m |

The stop is `Stall`, the operand the cone, the width 1.1102230246251568e-16
and the extent 0.20000000000000012 at both. Nine more poses, the same one
in a mirrored frame and at scale 1e3, are reported to refuse the same way,
at 1.15 ε to 1.33 ε.

**Where it came in:** pull request 10086 (merge 9041e5ac7, "projected hull
bounds leave T"). The pose certifies at all three ε on main at 2ae3bc967,
the merge before it that touches the edge's certificate, and refuses at
9041e5ac7 with the digits above. It refuses the same at 8fc6127e58, the
head of pull request 10021. Found by bisecting main's first-parent merges
that touch `edge_nurbs.rs`, `certify.rs`, `within_band.rs`,
`carrier_net.rs`, `descent.rs` or `intersect/` in `crates/geom-brep/src`.

**What is owed:** what bounds the last span's distance to the cone. The
end stands 0.64 ε from it (0.9 ε times the sine of 45°), so the bound is
about twice the distance there.
