---
id: main-red-a-rod-grazing-a-barrel-refuses-at-1e-6-since-pr-9607
kind: issue
title: Main red: a rod 30 ε deep in a barrel's bulge refuses its union at 1e-6 with a chord crossing its component's seat, since PR 9607
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
branch: oneround/rod-grazing-a-barrel
pr: 11605
---

`sweep::all a_rod_through_a_lofted_wall::a_rod_grazing_the_bulge_builds`
(slow set) fails at ε 1e-6 on clean main, `eb050a33d21`:

```
barrel, a rod 0.000029999999999999997 deep, Union: builds:
Join(BooleanJoin(SectionInvariant { face: FaceKey(4v1),
  what: "a carried chord would cross its component's seat" }))
```

The rod is 30 ε into the bulge of a lofted barrel. `SectionInvariant` is the
kernel's word for a defect of its own, so this is no honest refusal.

**Since PR 9607** (the march keeps a state within ε). Bisected at ε 1e-6 over
main's first-parent merges that touch `crates`: the merge before it,
`90996479223`, passes, and `604d4fe10e6`, its own, fails.

**Not traced:** which chord the join carries across, and whether the march
returns a different section there or the same one with another start. Nothing
was run at a smaller ε after the merge.

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all --run-ignored all \
  -E 'test(a_rod_grazing_the_bulge_builds)'
```

**Done when** the row passes at 1e-6, with its cause named.

**The cause.** The section is the same loop with another start. The march's
seed settle spent its 8 corrections at a residual of 0.72 ε. The walls cross
there at about 0.024 rad, so the point it kept, within ε of both, stood 59 ε
along the rod's wall from the vertex it was settled for. The rule before PR
9607 kept a state only at a hundredth of ε, and dropped that seed. The join
then read the loop's own vertex as past the loop's start, since it compared
the vertex and not its foot, and called the chord one that crosses the seat.

**The mend.** At 1e-6 the count, now 64, is what builds the row: the seed's
settle goes on to its target. At 1e-9 the target's second half is needed as
well: a settle stops there only when the correction it would take next is
within a hundredth of ε in metres, as its residual is. The join reads a site
at the seat by its foot; the row does not need that, and it is held by a unit
row of its own. What still ends a settle early is
`work/oneround/a-settle-still-converging-beside-a-touch-is-ended-by-two-idle-corrections.md`.
