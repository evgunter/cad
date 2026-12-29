---
id: a-shared-joints-fuzz-seed-excuses-a-crossing-of-two-arcs-within-eps
kind: issue
title: A fuzz seed finds two arcs whose joint the plane instance excuses and whose crossing, 0.3ε deep, lies past the band of the vertex
status: open
opened: 2026-12-27
priority: P3
cost: E
---


`crates/profile/src/plane_differential.rs`,
`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`, fails with
`CAD_TOLERANCE_EPS=1e-9 CAD_FUZZ_SEED=0x1655e0e5a0e8b113 CAD_FUZZ_EFFORT=1`:

> excused, and crosses: f64,
> Arc { c: (-1.8522748614262685, -0.6021664200682091), r: 0.7906488207848773, start: 12.10755431558485, sweep: -6.148056736994015 } ×
> Arc { c: (-1.6601790258197933, -0.6666121003512917), r: 0.5880308165445599, start: -0.3236877329468231, sweep: 2.7986312738427186 },
> its end to 0e0: 3.0147876321763077e-10 at 3.720599085212931e-5

It fails so on main at `b8a462eadad` and with main at `16df1621417` merged in.
Twelve runs of fresh seeds after that all passed, so it is rare.

**The crossing is within ε.** Two arcs share an end, and one passes through the
other 37 µm from it, by 3.0e-10 m at the most, which is 0.3ε. So no crossing
deeper than the tolerance is missed.

**The question is what the excuse covers.** The row's judge calls a crossing past
the band of the vertex a fault however shallow it is, and the instance says
nothing beside this joint (`took_in` is empty). `meeting::read` holds that a lobe
within the zero is the corner's own, however far along. Either the judge asks more
than that rule and is to take a lobe within ε, or the reader is to say that it took
the crossing in.

Found by ONEROUND on the unit of the profile's far arcs, which does not touch the
plane instance.
