---
id: a-tangent-pairs-touch-in-band-can-read-definitely-off-the-other-carrier-and-panic
kind: issue
title: A touch the census reads in band, at the band's edge, can read definitely off the other face's carrier, and the held check panics
status: closed
opened: 2026-12-21
priority: P1
cost: M
refs: [9742, the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier]
closed: 2026-12-21
pr: 9742
branch: boxfinish/census-held-panic
---

Raised by argument on `boxfinish/census-held-panic`, demonstrated by the
review of PR 9742, and cured there.

## The case

A cylinder wall of radius `r` tangent to a brick's face, the pair
recorded, and a brick corner at radial gap `g = k·ε(1 − k·ε/4r)` off the
wall's ruling edge. The gap reads in band, so the lane escalates and
`Declared::confine` asks `census::in_overlap_closure` of the corner. That
held it in band of the wall, and `census::placed` panicked: at ε = 1e-9
for `r` = 0.1, 0.01 and 0.001, at ε = 1e-6 for `r` from 1 to 0.001.

**The mechanism is systematic, not a last bit.** The gap is the distance;
`Held::check` reads the wall's implicit residual,
`(ρ² − r²) / 2r = g + g²/2r`, which passes `k·ε` while `g` does not.

## Closed

`in_overlap_closure` holds its touch on neither carrier, since the touch
may itself be read only in band: it asks `census::placement`. That is the
cure. In the case above the placement escalates, being in band of the
wall's edge, and `confine` reports that escalation.

A curved face whose carrier the point reads definitely off does not hold
it (`Some(false)`). No census touch is known to reach that arm; the row
`a_point_definitely_off_a_tangent_wall_is_outside_the_closure` asks the
reading directly. A planar face's offset is not read. On a plane the
residual is the distance, so the mechanism above cannot arise; and a touch
stands off the plane by no more than its gap to the face's cell and that
cell's own offset. No check is restored there, because that sum can pass
`k·ε` by the cell's offset with nothing wrong.

`census::placed` keeps the held premise for the points a
reading decided on the carrier, which stand a few `ε` off at most, short of definite at K = 10.
Row: `census::held_tangent_touch_rows::a_corner_at_the_escalate_edge_off_a_tangent_wall_escalates`.
