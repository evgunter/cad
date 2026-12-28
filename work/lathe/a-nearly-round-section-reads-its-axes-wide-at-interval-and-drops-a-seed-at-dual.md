---
id: a-nearly-round-section-reads-its-axes-wide-at-interval-and-drops-a-seed-at-dual
kind: issue
title: A nearly round section's axes come out wide at Interval, and a round one drops the seed that ovals it at Dual
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`Surface::swept_from_conic` (`crates/geom/src/surfaces/elliptic.rs`) reads a
swept conic's right section. The directions of a nearly round section's axes
are the angle of a vector of the size of the semi-axes' difference:

- At `Interval` the enclosure of that vector may hold zero, and the axes'
  enclosure is then every direction. The surface is right and wide. A body
  refuses on it where a sharper frame would certify.
- At `Dual`, a wall that is round at its value is stored as a circular
  cylinder with the mean's derivative. A seed that ovals it, such as a lean
  seeded at zero, moves the two semi-axes apart at second order in the lean,
  so its first derivative is right. A seed in one semi-axis alone is
  first order, and is dropped: a circular cylinder has no place for it.

## Done when

Either a caller that differentiates in the shape of a round section is given
an elliptic wall to hold the derivative, or the door says to its caller that
the seed is not held.
