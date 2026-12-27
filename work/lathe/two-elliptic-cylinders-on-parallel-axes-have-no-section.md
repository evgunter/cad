---
id: two-elliptic-cylinders-on-parallel-axes-have-no-section
kind: issue
title: Two cylinders on parallel axes, one of them elliptic, that touch along a ruling have no name for it, so two posts leaned one way that touch do not combine
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots, an-elliptic-cylinder-has-no-section-with-a-curved-surface]
---

Cut from `a-boolean-cuts-no-elliptic-cylinder-wall` and
`an-elliptic-cylinder-has-no-section-with-a-curved-surface` on 2026-12-24.

**Two walls ruled along one vector meet in rulings**, through the common points
of their sections, and the pair lists them (`CcStance::Abreast`,
`crates/geom-brep/src/pair_section/abreast.rs`). The count is the certified
walk's along the one section on the other wall; two posts leaned one way, one
through the other's flank, inside it, about it and clear of it, combine in all
four ways, and with a bore
(`crates/sweep/tests/two_walls_leaned_one_way_combine.rs`).

*Not yet*: a touch has no ruling listed. The walk leaves the stretch about a
double root unread, so the pose refuses by name
(`CcDecision::ParallelTurn`), also where two other rulings stand beside the touch.
Two round walls that touch list the tangent ruling. So two leaned posts that touch
from outside refuse in all four ways (`FallbackExtentUnsupported`), and so does
one that touches the other from inside and ends within it, where two upright ones
combine. One that touches from inside and runs past both caps combines as its
upright twin.

## Done when

Two leaned posts along one vector that touch, from outside, from inside and
beside two crossings, answer what two round ones do that touch so.
