---
id: a-long-leg-straight-on-from-a-short-one-is-refused-where-the-stored-corners-rounding-bends-them
kind: issue
title: A long leg drawn straight on from a short one far from the origin refuses at validation, for the stored corners' rounding
status: open
opened: 2027-01-02
priority: P1
cost: H
refs: [two-lines-share-a-carrier-is-read-over-the-leaving-line]
---


A short leg and then a long one straight on (`.tangent().line(len)`, which
promises one line) can be refused at validation. Two adjacent lines are one
carrier where the far end of the second is within ε of the first's line
(`joint_tangency`, `crates/profile/src/seg.rs`). The pair's own reading,
`line_sides`, settles on the longer line already. The first's line is drawn through its two stored corners, each
rounded at the sketch's distance from its origin, and a short chord magnifies
that by the ratio of the legs. At 900 m a step is 1.1e-13 m, so over 5 mm and
then 70 m it is about 1.6e-9 m: in the band at ε = 1e-9, and
`Gate::ChordSide` escalates. Past the band the pair validates, as a corner that
nobody drew.

Refused, of 2000 closed outlines a row, each a U of four legs at a random turn:

| ε | from the origin | short, long | pen that rounds each step | pen that sums them |
|---|---|---|---|---|
| 1e-9 | 900 m | 5 mm, 50 m | 0% | 2.0% |
| 1e-9 | 900 m | 5 mm, 70 m | 0.4% | 14% |
| 1e-9 | 900 m | 5 mm, 100 m | 13% | 32% |
| 1e-9 | 900 m | 5 mm, 500 m | 81% | 82% |
| 1.37e-12 | 900 m | 1 m, 20 m | 0.6% | 16% |
| 1.37e-12 | 900 m | 1 m, 200 m | 85% | 73% |
| 1.37e-12 | 50 m | 2 cm, 10 m | 20% | 37% |
| 1.37e-12 | 50 m | 2 cm, 100 m | 71% | 57% |

**PR 12468 widened it.** The first pen is main's before that PR, and the
second that PR's. Each of the second's corners is nearer its place, but the two ends of a short leg are then
two roundings where they were one, so its chord may be off by twice as much
and the refusals begin at half the ratio. At 1e-9 and 300 m or nearer, neither
refuses 5 mm and then 70 m.

**The cure is on a row of its own**,
`two-lines-share-a-carrier-is-read-over-the-leaving-line`: the joint of two
lines is asked one question, its turn over the shorter of the two, as
`crates/profile/README.md` ("Profile tangency") promises. The short chord's
rounding is then read over the short chord. Not built.

**Pinned red** by `a_long_leg_straight_on_from_a_short_one_far_out_validates`
(`crates/profile/tests/an_outlines_rounding_does_not_grow_with_its_length.rs`).

**What closes it**: a leg drawn straight on validates at every length and place
that the box holds, or the step refuses where it is drawn.
