---
id: the-boss-bodies-refused-at-1e-6-spend-twelve-minutes-first
kind: issue
title: At ε 1e-6 four tests of tangent rims take 12 to 14 minutes each to be refused
status: open
opened: 2026-12-28
priority: P2
---


## Finding

Four tests of `crates/sweep/tests/a_closed_conic_in_the_partners_face.rs` are red on the gate at every ε. At 1e-9 each fails in 99 to 172 s. At 1e-6 each takes 12 to 14 minutes to fail (opt level 1, four at a time on 4 cores, 2026-12-28, on the gate at b9e4e59b09c with PR 10468 merged in):

| Test | 1e-9 | 1e-6 |
|---|---|---|
| `a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair` | 118 s | 742 s |
| `a_boss_over_a_hole_by_pose` | 110 s | 745 s |
| `a_boss_over_a_hole_tangent_to_it_turned` | 99 s | 776 s |
| `ellipse_rims_tangent_outside_build_every_op` | 172 s | 858 s |

Before PR 10468 the first two-face pair the walk met in the boss poses refused at once, so they failed in seconds. That pair is now parted, and the walk goes on to pairs that spend the whole pair budget before they refuse. In the boss poses with two-arc rims that was the plate's top against half of the hole's wall when it was asked alone, at 217c8d4c80.

## Next

Not traced at this head: which pair spends the time in each test, and whether it is refused for a reason a cell at the vertex already shows. If it is, the walk can refuse there at once (`parted_in_a_smaller` is that ask for a pair stuck together). The tests stop being red with the pairs' own rows, and this one is about the time alone.
