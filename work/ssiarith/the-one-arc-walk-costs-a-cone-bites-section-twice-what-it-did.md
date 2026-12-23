---
id: the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did
kind: issue
title: The ℝ³ one-arc walk costs a marched section's tube certificates about twice what it did on 12-14: twelve seconds of a 1e-12 cone bite's forty-four
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by SCALAR lane `scalar/a-foot-reads-its-carriers-scale-once` on 2026-12-23, looking for what is left of a slow row once the foot's own cost is gone.

## Measured

`sweep::all cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section` at ε 1e-12, `sweep`'s `all` at opt-level 1 with the test crate at 0, alone on one machine:

| tree | wall |
|---|---|
| `78165e506` (12-14) | 31.2 s |
| PR 9203's merge `7e6ff5b63` with the lane's fix on it | 31.5 s |
| main `6fbcbd9ec` (12-23) with the lane's fix on it | 43.7 s |

Stack samples (45 on the first tree, 60 on the last), scaled to those walls: `certify::probe_tube_analytic`, and the `ssi::one_arc` walk that is nearly all of it, stand in 12 s on the first and 24 s on the last. Every other reader of the section is within a few seconds of what it was. On the last tree 12 s of the walk is in `one_arc::image_with`.

PR 9541 (merged 12-20) changed the walk to narrow each box until the meet stops shrinking it, and is the likely cause. That is a reading of the history: no merge was bisected.

## Fix

Bisect first. If it is the narrowing, narrow only a box whose first reading does not settle it, or stop where a narrower box could not change the answer. No verdict should move.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(=cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section)'`.
