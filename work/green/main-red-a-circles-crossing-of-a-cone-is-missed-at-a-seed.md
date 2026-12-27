---
id: main-red-a-circles-crossing-of-a-cone-is-missed-at-a-seed
kind: issue
title: main red (fuzz): a circle nearly along a cone's parallel crosses it and the crossing is not met, seed 0x60f75ce347ed6018
status: open
opened: 2026-12-27
priority: P1
cost: M
---


`geom-brep curve_face::cone_end_rows::an_arc_aimed_at_a_crossing_of_a_cone_is_answered_truly_or_refused`
draws its poses from a fresh seed on each run. At one seed it is red on main
at `aaf184d809f`, alone:

```
CAD_FUZZ_SEED=0x60f75ce347ed6018 CAD_TOLERANCE_EPS=1.37e-12 \
  cargo nextest run -p geom-brep --lib --profile ci \
  -E 'test(an_arc_aimed_at_a_crossing_of_a_cone_is_answered)'
```

    ε 1e-6: Circle { origin (-0.48287, 0.85023, 0.21489), axis (0.52890, 0.65351,
    -0.54148), radius 0.56567 } against Cone { apex (-0.22099, 0.77661, 0.58995),
    slope 1.03164 } on (3.1347264822997976, 3.532574195640327): the true root
    3.1424266609481033 on the arc is not met

**It is an answer that is wrong, and no refusal**: the reader says that the arc
meets the cone nowhere there, and it does. The circle's axis leans about 2e-4
from the cone's, and the root is 0.0077 rad inside the arc's start. Not looked
into further. Met on PR 10460's hosted run, which has no part in it.

**Closes when** the crossing is met or the pose is refused, and the seed is a
row of its own.
