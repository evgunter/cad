---
id: main-red-a-sliding-slab-over-an-angles-leg-leaves-six-leaves-open-at-1e-6
kind: issue
title: Main red at ε 1e-6: a slab sliding across an angle's leg leaves six leaves refused
status: closed
opened: 2026-12-24
priority: P1
branch: boxfinish/a-sliding-slabs-open-leaves-lie-in-the-band
closed: 2026-12-24
---

`editor-core::all a_gather_records_its_gate_once_at_every_taker::a_slab_sliding_across_an_angles_leg_certifies_past_the_angles_reach`
(`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs:652`)
is red on main at ε 1e-6: `receipt certified=10 refused=6 splits=15 holds=true`.
It passes at the default ε and at the least one. Seen alone on main
`411d03e633c` (probe 51667516703, 2026-12-24), and before that in the hosted
run of PR 10667, whose diff does not touch the census.

It stands beside the wide leaf's row, which PR 10267 moved and PR 10827 mends;
PR 10827 does not touch this one.

**Not traced**: which merge turned it, and whether the row's slide is too short
for that ε or a leaf that should certify does not.

**Done** when it is green on main at all three ε, with the cause named. (Filed
by the LOFTMATCH orchestrator)

**2026-12-24, closed: the row's fixed count was wrong, and no leaf is wrongly
refused.** The row came with PR 10267 and was already red at 1e-6 on that PR's
head merged with main: no later merge turned it. Where the slab's end stands
level with the angle's point, the reading is the slide's distance from level,
and it is in band under `Kε`, which is 10 µm at 1e-6. The six leaves are those
that meet that zone: one lies wholly inside it, and the outer two hold its two
ends. At 1e-9 the zone is 10 nm and the sixteen leaves halve down to one about
it, hence 15. The row now asks that each open leaf meet the zone and be no
wider than it, or than the drive's leaves let it be. (BOXFINISH)
