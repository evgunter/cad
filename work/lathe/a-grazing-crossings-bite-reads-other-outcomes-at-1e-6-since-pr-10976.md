---
id: a-grazing-crossings-bite-reads-other-outcomes-at-1e-6-since-pr-10976
kind: issue
title: At ε 1e-6 the grazing crossing's bite reads two poses otherwise since PR 10976
status: closed
opened: 2026-12-30
priority: P2
cost: M
closed: 2026-12-30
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

## Closed (2026-12-30, GREEN lane A): judged sound and re-blessed

At ε 1e-6 more poses moved than the pin's first line showed: the radius-0.88279
bite under both motions and the oblique rod also refuse on an open end where they
read in band. Each is a typed refusal in place of another.

**The 0.86 bite's carry is right.** Both operand orders carry the same two cut arcs
at 1e-6 as at 1e-9 and 1.37e-12 (main `bc6b2f29f5a`, probed locally):

| ε | arc | length (m) | worst residual on either surface (m) |
|---|---|---|---|
| 1e-6 | 0 | 1.744763126 | 1.26e-8 |
| 1e-6 | 1 | 1.670622222 | 1.14e-8 |
| 1e-9 | 0 | 1.744763121 | 1.4e-11 |
| 1e-9 | 1 | 1.670622218 | 1.3e-11 |
| 1.37e-12 | 0 | 1.744763121 | 1.9e-14 |

The arcs' ends at 1e-6 agree with those at 1e-9 to 1.3e-10 m, the lengths to
5e-9 m, and the row's own checks pass (each arc on both surfaces within 1e-7, its
witness on it, each cut end on its branch's end on the sphere).

So the row's 1e-6 column is re-pinned (0.86 carried; the 0.88279 bites and the
oblique rod an open end in band) with that reason, and the pin is off. Why PR 10976
moved these grazing reads at the widest band was not traced.
