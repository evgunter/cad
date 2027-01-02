---
id: a-long-leg-straight-on-from-a-short-one-is-refused-where-the-stored-corners-rounding-bends-them
kind: issue
title: A long leg drawn straight on from a short one far from the origin refuses at validation, for the stored corners' rounding
status: open
opened: 2027-01-02
priority: P1
cost: H
---


A short leg and then a long one straight on (`.tangent().line(len)`, which
promises one line) can be refused at validation. Two adjacent lines are one
carrier where the far end of the second is within ε of the first's line
(`joint_tangency`, `crates/profile/src/seg.rs`; so does the pair's own reading
in `line_line`). The first's line is drawn through its two stored corners, each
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

**What may cure it, not tried**: reading the pair against the longer leg's
line, where the short one's far end is off by its own rounding alone. It would
also read as one line a real turn that the short leg does not show, which
`a-long-line-after-a-short-leg-refuses-both-as-a-corner-and-as-a-continuation`
is about.

**Pinned red** by `a_long_leg_straight_on_from_a_short_one_far_out_validates`
(`crates/profile/tests/an_outlines_rounding_does_not_grow_with_its_length.rs`).

**What closes it**: a leg drawn straight on validates at every length and place
that the box holds, or the step refuses where it is drawn.
