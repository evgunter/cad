---
id: main-red-a-rod-grazing-a-barrel-by-30-eps-ends-as-a-section-defect-at-1e-6
kind: issue
title: Main red (slow set, ε 1e-6): a rod grazing a barrel's bulge by 30 ε ends its union as a SectionInvariant defect
status: open
opened: 2026-12-24
priority: P1
cost: M
---


Found by `sectarms/a-loop-on-a-spline-chart` (PR 10689) on 2026-12-24 and
run again on main at `a5a1582f63`, where it is red with the same panic. The
branch reads the same.

## What

`a_rod_through_a_lofted_wall::a_rod_grazing_the_bulge_builds`
(`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`), at
`CAD_TOLERANCE_EPS=1e-6`, the rod 30 ε (3e-5) deep in the barrel's bulge,
the first op it asks (`Union`):

```
Join(BooleanJoin(SectionInvariant { face: FaceKey(4v1),
  what: "a carried chord would cross its component's seat" }))
```

(`crates/topo/src/chord_join.rs`, `ChordJoinRead::CarriedForward` not read
positive). The pose built at 1e-6 with main at `8c8754a71a`, and the row is
green at 1e-9 and 1.37e-12. It is a refusal and no wrong body, but one that
names a broken invariant for a pose that is only small. The later ops were
not reached. The row is in the slow set, so no PR's gate ran it.

## Which change

Between `8c8754a71a` (07:35 -0800) and `728bc73125` (18:07 UTC), not
bisected. The first-parent merges there that touch the section's carrier or
the join's chords include PRs 10392, 9031, 9607, 10545, 10698 and 10365.

## Done when

The merge is named, and the row is green at 1e-6: the lens builds again, or
the pose refuses as undecided and the row admits that by name.
