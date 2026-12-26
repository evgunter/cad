---
id: main-red-a-rod-grazing-a-barrel-refuses-at-1e-6-since-pr-9607
kind: issue
title: Main red: a rod 30 ε deep in a barrel's bulge refuses its union at 1e-6 with a chord crossing its component's seat, since PR 9607
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: oneround/rod-grazing-a-barrel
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
