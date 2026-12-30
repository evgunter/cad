---
id: a-rod-and-a-post-that-touches-its-wall-refuse-as-two-tools-in-one-order
kind: issue
title: A bored block or ball and a post as wide as its bore refuse as a kernel bug, and so do a rod and such a post as two tools in one order
status: closed
opened: 2026-12-25
closed: 2026-12-30
pr: 12314
priority: P0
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

**One bore and one post** (2026-12-29, main `31004f8997e`, through Python). A block of 2 × 2 × 2 about the origin, bored
through along y with radius 0.5, and a post of 1 × 1 along x, from -1.5 to 1.5, whose sides at z = ±0.5 touch the bore's
wall. Cut, joined and met, in both orders, all six refuse with the same words. Two plain parts and no other verb to
turn to, so P0.

| Scene, all six results | Bore's seams at ±x, or turned 30° | Bore's seams at ±z, where the post touches |
|---|---|---|
| Block, post from -1.5 to 1.5 | refuse with these words | cut and join build; met: "the parting is not built" |
| Ball of radius 1 bored so, post from -0.9 to 0.9 or longer | refuse with these words | as above |
| Block, post from -0.9 to 0.9, its ends inside | cut and join build; met: a contact record "could not be read" | as above |
| Block, post 0.8 wide | build | build |

The cut refuses too with a post 0.6 high, and with one that touches the bore on one side alone. A post 0.9998 wide
builds, and so does the bare rod less the post.

## Where

Raised at `crates/topo/src/boolean/ops.rs:7089`. Not traced.

## Done

When both orders give one solid, or both refuse a post that touches the wall as
what it is.

## Resolution

The post's side touches the bore's wall along a line, and each solid cuts the
other's face, so the join divides both faces of the recorded contact.
`place_found` (`crates/topo/src/boolean/ops.rs`) allowed for one divided face.
Each face now goes to the carry (`landings`) as its own pieces, chords and
removed parts, and the carry keeps the pairs that meet.

Both orders of the two tools build, and give one volume and one table of names.
The bored block and the post cut and join wherever the seams stand. Rows:
`crates/editor-core/tests/a_post_as_wide_as_the_bore_it_crosses.rs`.

What still refuses, or takes names by an order, has rows of its own:

- the common part: `a-post-as-wide-as-a-bore-refuses-to-meet-the-bored-block`;
- a ball, a rod and a post, joined:
  `a-ball-a-rod-and-a-post-joined-take-names-by-the-order-of-the-members`;
- two solids that were each cut before, joined:
  `two-solids-each-cut-before-refuse-the-names-of-their-join`;
- one cut by a bore that opens into a cone, and the post:
  `one-cut-by-a-pocket-and-a-groove-names-by-the-order-of-its-tools`.
