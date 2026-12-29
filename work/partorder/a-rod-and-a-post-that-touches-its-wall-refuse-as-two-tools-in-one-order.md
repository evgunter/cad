---
id: a-rod-and-a-post-that-touches-its-wall-refuse-as-two-tools-in-one-order
kind: issue
title: A block less a rod and a post whose sides touch the rod's wall refuses as a kernel bug when the rod is listed first
status: open
opened: 2026-12-25
priority: P1
cost: M
---


## Witness

A rod of radius 0.5 about the vertical line x = 1, y = 0 (a full revolve, z from
-1 to 1), and a post x from 0.9 to 1.1, y from -0.5 to 0.5, z from -2 to 2,
whose two sides at y = ±0.5 touch the rod's wall. A block x from 0.3 to 3, y
from -2 to 2, z from -1 to -0.1, less both. Measured at `f64` and the default ε,
through Python, on main `61e3382bf6` and on the branch of PR 11096, which
changes nothing here:

| Tools listed | Result |
|---|---|
| post, rod | builds: 12 faces, 36 edges, 24 vertices |
| rod, post | refuses |

> the Boolean op refused: A/B lockstep invariant violated: a row the reduction
> found names two faces the join divided (kernel bug or corrupt reduction)

The rod's seam at 0, 30 and 180 makes no difference. The half of the rod at
x < 1.1 refuses the same way, with this block and with one x from -2 to 3, y from
-2 to 2, z from -0.5 to 0.5.

**As a union too** (2026-12-29, main `08169ab583`): a ball of radius 0.7 with its
poles on z, a rod of radius 0.5 along z, and a post of 1 × 1 along x or y,
unturned, so as wide as the rod. Their union refuses with the same words in some
orders. 42 scenes of a sweep of balls, rods and posts gave it
(`review-probes/names-12230/zn_least.py` at `073b33a4045` on `doors/lists-keep-their-entries-review`). P1 for
that: three plain parts, in a verb that has no other way round to offer.

## Where

Raised at `crates/topo/src/boolean/ops.rs:7089`. Not traced.

## Done

When both orders give one solid, or both refuse a post that touches the wall as
what it is.
