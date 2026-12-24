---
id: site-is-around-without-the-circle-so-one-question-has-two-families-of-names
kind: issue
title: Site is Around without the circle, so how near and how far a cover stands has two families of names
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the review of PR 10581 (its S4, second half).

`geom::cover::Site` is `Around` without the circle: a point or a line,
where `Around` is a point, a line or a circle. So `Cover` answers one
question, how near and how far the region stands from something, under two
families of names:

- from a `Site`: `nearest_from`, `farthest_from`, `distance_range`;
- from an `Around`: `nearest_about`, `farthest_about`, `range_about`,
  which on a point or a line hand on to the first three.

Nothing in the names says which to call, and a reader that holds one type
cannot call the other family's.

No value is wrong. What the split carries today is that a circle's two ends
are one walk (`Core::through` reads both ends of the range from the circle's
axis line for each of its own), where a point's or a line's are two
readings.

## The fix

One type and one family, or names that say what differs. Either touches
every reader of a cover's distance, so weigh it with
`a-covers-nearest-from-a-point-has-two-homes-near-and-node-distance-range`,
whose cure edits the same functions.
