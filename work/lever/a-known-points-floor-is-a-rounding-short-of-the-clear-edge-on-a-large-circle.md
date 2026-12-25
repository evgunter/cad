---
id: a-known-points-floor-is-a-rounding-short-of-the-clear-edge-on-a-large-circle
kind: issue
title: A point known clear of another edge carries a floor a rounding short of the band's far edge, on a circle of 393 m
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P3
cost: E
refs: [11062]
---

## The finding

`geom-brep` `claim::edge::rows::stand_off::an_answer_is_the_edges_own_stand_off_anywhere_in_space`
(`crates/geom-brep/src/claim/edge/rows/stand_off.rs`) searches from a
random seed, and is red at the seed `0xa4d070d81184e48b`, whatever
`CAD_TOLERANCE_EPS` is (the row takes its own bands).

Case 17, at a zero of `1e-12`: two near copies of one arc, on circles of
393 m, their shared corner about half a metre from the origin.
`edge_side` answers `Clear`, and the known point's floor
(`SomeNonzero::floor`) is `9.9855e-12`. The row asks a floor of at least
ten zeros, `1e-11`, less nothing. The true stand-off there is `9.9964e-12`,
so the point does stand past the floor that it carries; what falls short is
the far edge of the band, by 0.15%.

So either the decision admits a reading a rounding short of the far edge
and the floor is honest, and the row should allow that rounding; or the
floor is read less tightly than the decision was. Not traced.

`1e-12` is under the least tolerance admitted (`.config/least-eps`,
`1.37e-12`).

## Replay

`CAD_FUZZ_SEED=0xa4d070d81184e48b cargo nextest run -p geom-brep -E 'test(an_answer_is_the_edges_own_stand_off_anywhere_in_space)'`

Found on PR 11062, which changes nothing that this row reads.

## Closed

The floor is honest and the row asked too much. `clear` decides
`StandsClear` on the point's offset, here `1.00093e-11`, and hands out that
number less what is left along the edge between the foot found and the true
one, `2.4e-14`, so that the floor is a bound from below. The row now lets
the floor fall short of the far edge by a posed reading's rounding budget
at the pair's longest length, and still asks that it is not above the true
stand-off. The case is a row of its own,
`a_known_points_floor_is_under_the_number_decided_on_a_large_circle`. No
kernel code changed.
