---
id: a-start-in-band-of-a-seams-ruling-refuses-as-a-kernel-fault
kind: issue
title: A union refuses as a kernel fault where a rim's start stands in band of a rod's seam that runs along the line they touch on
status: open
opened: 2026-12-24
---

## What

Found by `reachhold/covered-touch-inside`, outside its fence. The union
below refuses `ClassificationInvariant { what: "surviving record with an
On code after srecledges" }` (`crates/topo/src/boolean/recl.rs`) in both
operand orders. That is a kernel-fault kind, on a pose that is only close.

- Three quarters of a puck, `r = 1`, `y ∈ [−0.3, 0]`, about `y`, its rim
  arc starting at angle π/2.
- A rod `r = 0.25` along `x` on the puck's top, over `[−1.5, 1.5]`, its
  axis at `z = −(1 − ½·√ε)`, its seam along the line it touches the top on.

So the ruling cuts a chord off the puck whose arc rises `½·√ε` over it,
and the arc starts at the top of that rise, half way between its two
touches. The start is on the rod's wall by the band, and off the ruling
by `½·√ε`.

Read at ε `1e-6`, `1e-9` and `1e-12`, the same at each. Started a tenth
of the half chord either side, the union escalates
(`Coincidence(Sectors)`) at `1e-9`. With the seam elsewhere it escalates
at the census. It does not come from that branch: with `touch_inside`
switched off the answer is the same.

The helpers in `sweep/tests/a_covered_curve_touching_twice.rs` build both
solids: `puck(FRAC_PI_2, 1.5 * PI)` and `rod` with
`d = 1 − 0.5 * eps().sqrt()` and `seam: ON_THE_RULING`.

## Owed

The union, or a typed refusal that names the two sectors it could not
tell apart.
