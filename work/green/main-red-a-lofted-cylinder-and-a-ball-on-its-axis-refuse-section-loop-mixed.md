---
id: main-red-a-lofted-cylinder-and-a-ball-on-its-axis-refuse-section-loop-mixed
kind: issue
title: main red: a lofted cylinder and a ball on its axis refuse every boolean, SectionLoopMixed, since PR 10392
status: closed
closed: 2026-12-24
opened: 2026-12-24
priority: P1
cost: M
---

Found by SECT's `sect/spline-wall-chord-proof` lane (PR 10717) on 2026-12-24.

`sweep::all a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form`
(slow set) refuses at the default ε where it held its closed form:

```
the cut cylinder builds: Err(Join(BooleanJoin(SectionLoopMixed { face: FaceKey(4v1) })))
```

**Since PR 10392** (`8b72481dd7`, SECTARMS, germs along a spline edge).
Bisected over main's first-parent merges that touch the kernel's sources:

| main at | the row |
|---|---|
| `ed1e88737f`, `3638927cc5` (the merge before) | passes |
| `8b72481dd7` | refuses |
| `a7896e1c6a`, `a5a1582f63`, `411d03e633` | refuses |

**It is the pose, not the pair.** `lofted_cylinder(2)` with the ball of
radius 1.5, on that lane's branch with main merged in:

| Ball's centre | ε | ∖, ∩ and ∪ |
|---|---|---|
| `(0, 0, 2)`, on the axis | 1e-9 | all three refuse `SectionLoopMixed` |
| `(0.11, 0.06, 2)`, `(0.11, 0.06, 1.9)`, `(0.2, 0.1, 2.1)` | 1e-9 | all build |

On the axis it refuses at 1.37e-12 too, and builds at 1e-6. The section
there is a level circle that crosses the four seams of the loft's walls,
and passes through no corner.

`loop_roles` (`crates/topo/src/boolean/join.rs`) refuses so where both
loops of a section read one side, and its doc calls that a kernel defect.
**Unmeasured:** which of the PR's three readings gives the wrong side: the
germ matched with its edge's other end, the one-run reading, or the spline
wall passed over once it is proved far off.

## Reproduction

```
cargo nextest run --profile ci --ignore-default-filter -p sweep --test all \
  -E 'test(a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form)'
```

## Closed (2026-12-24)

Main mended it before this row landed: the row passes on PR 10717's branch
with main at `8a9c9927d6` merged in, and refused with `411d03e633`. Which merge
between the two did it is not bisected.
