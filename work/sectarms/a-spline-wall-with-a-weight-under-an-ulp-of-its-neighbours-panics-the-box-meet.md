---
id: a-spline-wall-with-a-weight-under-an-ulp-of-its-neighbours-panics-the-box-meet
kind: issue
title: "A spline wall with one weight under an ulp of its neighbours panics a debug build in RectRead::met: the points refuse a window that the first-order box certifies"
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by the reviewer of PR 10060, 2026-12-23, on main `c0ebea16df`.
That PR neither makes nor changes it.

`RectRead::met` (`crates/geom-brep/src/ssi/enclose.rs:1528`) holds a
`debug_assert!` that a window the first-order box certifies has certified
points too. A wall that the constructor accepts breaks it on the whole
patch, the first window that the sweep reads.

**The pose.** A biquadratic single-patch bowl over the plane z = 0, knots
`[0,0,0,1,1,1]` both ways. Control point `i` in 0..9 has
x = `[0.13, 0.1, 0.07][i % 3]`, y = `[-0.23, -0.2, -0.17][i / 3]` and
z = `[hi, mid, hi, mid, lo, mid, hi, mid, hi][i]`, with hi 0.0063,
mid -0.0009, lo -0.0081. Every weight is 1 but the centre one (index 4).
The band is linear at ε 1e-9.

| centre weight | answer |
|---|---|
| 3e-16 and above | `Ok` |
| 1e-16 down to 1e-300 | the panic |
| 1e5 | declines on the cell budget |
| 1e100 and above | declines: no finite bound on the chart's speed |

**Reached from** `SsiLane::marched().spline(pose, band)` and `.whole`,
through `sweep_for` and `value` (`spline_implicit/sweep.rs:238`) to
`NurbsBoxes::rect_box`. The panic was run through both.

**What it costs.** A debug or test build panics. A release build has no
assertion and goes on to `self.first.meet_sound(points)`, which keeps the
certified box where the points refuse; that is sound by reading, and was
not run. No wrong answer is known.

**Not known:** why the points refuse there. The reviewer's guess is that
the cut net's weight bound rounds to zero or below. The repair follows
from that: either the points certify what the first-order box does, or
the assertion's premise goes and the comment above it with it.
