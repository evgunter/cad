---
id: an-ellipse-arc-of-factor-under-one-lifts-back-with-its-size-moved
kind: issue
title: An ellipse arc squeezed by a factor under 1 lifts back with its size off by its vertices' rounding over that factor
status: open
opened: 2026-12-24
priority: P3
---

Found by the review of `ellipse_to` (PR 10480, M6). `ellipse_to` states a
ratio and no size, so a replay reads the size off the leg's start, and
undoing a stretch by `factor` divides the rounding of that vertex by it. A
loop drawn one way round and lifted the other starts at the other vertex.
Of 1000 random legs at each distance from the origin, reversed and lifted:

| centre at | factor | legs drawn | mismatches before PR 10480's fix | farthest a value moved |
|---|---|---|---|---|
| 10 m | 0.01 | 915 | 1 | 1.1e-11 |
| 100 m | 0.01 | 915 | 54 | 7.2e-11 |
| 1 km | 0.01 | 915 | 499 | 5.5e-10 |
| 1 km | 0.1 | 962 | 51 | 2.4e-11 |
| 1 km | 0.5 | 975 | 1 | 1.4e-12 |
| 1 km | a circle | 982 | 0 | 1.4e-12 |

The lift no longer calls such a loop a mismatch. It compares an ellipse
arc's size and sweep by two points of the loop, the start's foot on it and
its end (`ellipse_values`, `crates/profile/src/lift.rs`), each held as a
vertex is, and answers `ValueEqual`. The movement itself is what this row
is for. It bounds what `ValueEqual` says too: a start that stands off its
stored ellipse by no more than the lift's allowance for a coordinate
(1e-12 m, or 4096 ulps of it, which is 4.7e-10 m at 1 km) passes. Each of
its two coordinates has that allowance, so the start may be √2 times it
off, and a semi-axis that over the factor: 6.6e-8 m at 1 km and 100:1.

**Writing the stretch along the longer axis, by a factor over 1, does not
do it as things stand.** The leg stores the axis that it was written along
as its principal one, so a squeezed ellipse would come back with its two
axes exchanged, and every such loop that lifts bit for bit today would
not. It wants either a step that carries the size, as
`the-lift-center-writer-loses-the-stored-radius-bits` asks for a circle, or
a stored form that names its longer axis first whichever way it was
written.
