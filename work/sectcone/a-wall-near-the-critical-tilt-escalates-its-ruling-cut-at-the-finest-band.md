---
id: a-wall-near-the-critical-tilt-escalates-its-ruling-cut-at-the-finest-band
kind: issue
title: A wall through the apex near the critical tilt escalates its ruling cut at ε 1e-12 before any march
status: open
opened: 2026-12-17
priority: P3
cost: M
---


Disclosed by the fix pass of PR 9527 (`sectcone/r3-node-exit`), in
`crates/geom-brep/tests/cone_pair_section.rs`
`a_partner_near_the_critical_tilt_carries_or_refuses_its_seed_in_the_node`.

**The pose.** The unit cone (`α = π/4` about `z`, apex at the origin)
against the cylinder of radius `0.5` whose axis runs along the bisector
of the rulings at azimuth `π/2 ± 0.2`, offset `0.5` along their plane's
normal, so the wall touches the apex with its tangent plane holding
those two rulings, its normal at `0.700` to the axis against the
critical `cos π/4`. The region is the fixture's ball of radius 5 about
the origin.

**What it does.** At ε `1e-6` and `1e-9` the section is built and its
apex node read (the row pins the march's seed refusal and the
certificate cube's narrowing there). At ε `1e-12` `pair_section` refuses
before any march: `SectionError::Escalated`, predicate
`ruling_cut_straddle`, the cut's enclosure `[−1.31e-11, 1.79e-11]`
against the band `(1e-12, 1e-11)`. The sweep's reading of a meeting's
side of the ball the march ends at (`pair_section/ruling.rs`,
`Row::Cut`) straddles the band on a floor cell.

**Not yet known.** Whether the floor cell's enclosure is too wide at
that ε, or a meeting lies within `1e-11` of the region's ball. The row
skips this one pose at ε below `1e-10`, and only on that predicate.

**Done when.** The pose is built at ε `1e-12`, or it refuses for a reason
the pose itself owns, and the row's skip is removed.
