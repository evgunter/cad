---
id: a-grazing-crossings-bite-reads-other-outcomes-at-1e-6-since-pr-10976
kind: issue
title: At ε 1e-6 the grazing crossing's bite reads two poses otherwise since PR 10976
status: open
opened: 2026-12-30
priority: P2
cost: M
---


## What

`geom-brep::all cone_pair_section::a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc`
(`crates/geom-brep/tests/cone_pair_section.rs`) pins each pose's outcome at every ε.
At ε 1e-6 two of them read otherwise, in both operand orders:

- the bite over the ball of radius 0.86 about (0, 1.3, 1): `carried`, pinned `read in band`;
- the bite over the ball of radius 0.88279: `open end in band`, pinned `read in band`.

The other poses read as pinned. The 12-29 nightly passed it at the default ε and the least.

**Turned by this program's PR 10976** ("A leaned extrusion's curved wall combines
with round holes, balls, rings, cones and other leaned posts", merge `97ff94cf10c`):
green at `0c68a56d99d` just before it, red at the merge, over main's merges from the 12-28
nightly `2d867c8eb8d`, bisected locally by GREEN
lane A. Still red so on main `f398916ed7e`.

A `carried` where the row pinned a read in band may be the better answer, but it is
a carry nobody has judged at this pose, so it is pinned and not re-blessed.

## What would close it

Read why the elliptic-wall work moves these two grazing poses at 1e-6, judge the
0.86 carry, and re-pin the outcomes with that reason, or put them back. A fix takes
the pin out.
Pinned at 1e-6 from `work/green/main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367.md`.
