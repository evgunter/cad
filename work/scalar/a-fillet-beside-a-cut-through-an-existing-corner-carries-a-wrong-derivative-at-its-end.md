---
id: a-fillet-beside-a-cut-through-an-existing-corner-carries-a-wrong-derivative-at-its-end
kind: issue
title: a fillet beside a cut that passes exactly through an existing corner carries a wrong derivative at its arc's ends
status: open
opened: 2027-01-02
priority: P3
cost: M
---


Measured on PR 11604, and alike on the main before it. Not traced.

A roof with its ridge along `z` (faces of slope 0.3, 5 m deep below the
ridge, from `z = −30` to 30) is cut by the plane `y + c·z = 0` through
the origin, and the ridge of what stands below it is filleted at `r = 1`.
At `c = 0.1` the plane passes exactly through the prism's far corners
(`y = −3` at `z = 30`). The end arc's point at its first end, as `c`
moves:

| `c` | `dz/dc` at `Dual` | backward difference | forward difference |
|---|---|---|---|
| 0.0999 | −8.637703 | −8.637712 | −8.637695 |
| **0.1** | **−15.604895** | −8.620445 | −8.620428 |
| 0.1001 | −8.603222 | −8.603230 | −8.603213 |
| 0.2 | −2.155109 | −2.155111 | −2.155107 |

(Differences at a relative step of 1e-6; 1e-4 and 1e-5 close on the
same value from each side.)

So the arc's end does not kink there: both sides have one slope, and the
derivative at the corner is neither. It also has an `x` and a `y` part
(∓2.328, 0.698) where both differences have none. The arc's other end is
the same, mirrored, and its middle is right (−4.403). The wrong part is in
the arc's parameter range: `t₀` and `t₁` carry a derivative of ±2.4307 at
the corner and 1e-15 beside it. So the carrier is right, and the arc's
ends are derived from something that the exact corner changes.

Where to look first: what `split` keeps for a vertex that already stands
on the cutting plane. Its position does not move with the plane, and the
trimline's foot on the end face may be read from it.

## Done when

The first end's derivative at `c = 0.1` agrees with the two differences,
or the read refuses there.
