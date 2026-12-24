---
id: a-slanted-holes-growth-is-mostly-undecided
kind: issue
title: A hole or a branch slanted by more than about 60 degrees from square is mostly not judged by its growth
status: open
opened: 2026-12-24
---


`geom_brep::growth` spends its work before it reaches the size asked for
where two cylinders' axes are far from square to each other. A review of
PR 10456 took 80 random poses of a hole or a branch, slanted by up to 77
degrees from square and off the shaft's axis: every one up to about 60
degrees was decided, and most beyond it were not, 15 of the 80 in all. None
was decided wrongly.

**Today** these answer `GrowthRefusal::Undecided` with the size that is
proved, and the blend battery words that as a limit of the reading
(`UngrownWhy::Undecided`).

The rim of such a hole is long and turns sharply at its two far ends, where
the ball's path turns more sharply still, so its cells are narrow there.
That is the likely cause, and it is not measured apart from the angle.

## Done when

A hole slanted by up to 75 degrees is judged at the sizes that a part has,
or what stops it is measured and stated.
