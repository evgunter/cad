---
id: main-red-a-sliding-slab-over-an-angles-leg-leaves-six-leaves-open-at-1e-6
kind: issue
title: Main red at ε 1e-6: a slab sliding across an angle's leg leaves six leaves refused
status: closed
closed: 2026-12-25
opened: 2026-12-24
priority: P1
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

## Closed (2026-12-25, PR 10525)

Green at all three ε. The cause: the leaves left open were refused on
`topo::SolidPointRead::Edge`, about the slide where the slab's end stands
level with the angle's point. A containment ray asked an edge its gap before
asking where along it the ray passes, so an edge the ray does not meet left
its gap in band. The order is now the other way, and the slide certifies in
one leaf. The row builds members about that slide and holds each to the
witness's part. Which merge turned the row red at 1e-6 was not traced.
