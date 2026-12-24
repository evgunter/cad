---
id: a-loops-mean-width-over-a-box-reads-its-area-low-and-its-perimeter-high
kind: issue
title: Over a box a planar loop's winding divides its area's low end by its perimeter's high end, so a slab's walls decide only from (1 + depth_hi)·10ε
status: closed
opened: 2026-12-22
closed: 2026-12-25
priority: P3
cost: M
---

Found by the switch's deletion, which lets a sweep's finish run at the box scalars. Measured on its
branch at `9b416b0b89`, default ε.

`bool_ring_run_winding` (check 6; `crates/topo/src/loop_winding.rs`) reads a planar loop's mean width `2A/P`.
On a wall of a unit slab `d` deep that is `d/(1 + d)`, least at the box's low end. Over a box the quotient
takes `A` at the depth's low end and `P` at its high end, `d_lo/(1 + d_hi)`, so the sign is decided only from

`d_lo = (1 + d_hi)·10ε`.

Predicted 20, 30 and 40 ε for high ends 1, 2 and 3 m; measured 20.000, 30.000 and 40.000. The true
margin is decided from about 10ε.

**What it costs.** Check 6 exempts an undecided winding, but the escalation stays on the node, so a leaf
whose low end lies between the two bisects where one replay would do. Nothing is certified wrongly.

**The witness.** `m10_3_driver_interval::the_certification_width_is_no_longer_bounded_by_epsilon` pins the
ceiling at `(1 + d_hi)·10ε`; it goes back to `10ε` when this closes.

**A fix, not designed:** read the quotient monotonically in the box's variables, or decide `2A − 10ε·P`,
which reads each quantity once.

**2026-12-25, closed.** PR 10435 reads which way a planar loop turns off its
area against `ε·P`, and then off a point that it winds round
(`crates/topo/src/loop_winding/turn.rs`), and no longer divides the two. On the
switch's deletion, with that PR in it, the one-leaf width on the unit slab
settles at `10ε` from the flip, as on main, and the witness row is main's
again. (BOXFINISH)
