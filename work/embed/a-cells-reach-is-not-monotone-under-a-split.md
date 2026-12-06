---
id: a-cells-reach-is-not-monotone-under-a-split
kind: issue
title: A cell's reach is not monotone under a split: a half-cell's ball is not inside its parent's, so a child can reach an edge or a vertex its parent is clear of
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

From EMBED's lane `embed/one-unread-corner` (2026-12-06), measuring the
claim its unit rested on: "a smaller cell's poses are a subset of its
parent's".

A cell's local boundary is `Local::of(b, ball, band)`
(`crates/topo/src/injective.rs`, `Local::of`, line 1027): every edge and
vertex of the face its ball is not decided clear of. The ball is
`chart_ball` (`injective.rs`, `chart_ball`, line 9514): the ball about
the image of the rectangle's MIDDLE point that holds the rectangle's 3D
enclosure (`Ball::holding`, `crates/topo/src/cell_region.rs`). A half
of a cell has its own middle and its own ball, and that ball is not
inside the parent's. In the plane: the box `[-1, 1]²` has radius `√2`
about the origin; its half `[0, 1] × [-1, 1]` has centre `(0.5, 0)` and
radius `√1.25 ≈ 1.118`, so it reaches `(1.618, 0)`, outside the parent's
ball. So reach (`Local`) is not monotone under a split, for edges and
for vertices alike.

**Measured** on `posed_rows`' spherical triangle (`triangle()`: circles
`x = A` and `y = A`, the equator; `T` where the circles meet), halving
each axis from three start cells to depth 9: 1,341,468 parent→child
pairs, 83 children reaching the circle `x = A` that their parent does
not. Every one traced is a child holding `T` while its parent is
clear of `T`; e.g. parent `u (0, 0.8) v (1.2609375, 1.275)`, child
`v (1.2609375, 1.26796875)`, which is a vacuous cell (above `T`'s
latitude) that nonetheless reaches `T`. No pair was found where both
cells hold a vertex and the child reaches a circle not through it.
Pinned: `injective::posed_rows::the_corner_at_t_is_stuck_down_a_halving_and_in_halves_reaching_t_anew`
holds three such halves as fixtures.

**What it does NOT break.** The ball holds the cell's own enclosure,
so whatever is IN a cell is always in its reach; what moves is only
what counts as NEAR. A certificate is read over what the cell holds,
so this changes no certificate's premise by itself.

**What it did break, and was repaired.** The posed predicate for a
corner no chart reads asked only the poses of the circles in the
cell's reach, so `Structural` at a vertex ("no smaller cell holding it
reads this corner") was not true by construction: a smaller cell could
reach a circle and be read in its pose. `unread_corners` now asks every
pose of the face (PR on `embed/one-unread-corner`).

## The question it leaves

Which other readers lean on "a child's reach lies inside its parent's",
or on "a cell holding a vertex reaches every edge through it" (the
second holds only while the arc decision follows the point decision,
which `Local::of` asks separately). Candidates found by
`grep -n "smaller cell" crates/topo/src/injective.rs`, not audited:

- `stuck`'s doc: "every smaller cell holding that vertex reaches both
  its arcs" (`injective.rs`, `stuck`);
- `poses_of`'s pose left out where a shared edge is no coordinate line:
  "that edge is shared by every smaller cell of the pair";
- `present_posed`'s two cost guards: "a cell every smaller cell of the
  pair also holds unread";
- every `Structural` locus typed from what the cell reaches rather than
  from a fact of the face and the locus
  (`nothing-checks-a-stuck-parts-locus-against-what-a-smaller-cell-reads`
  is the census of those sites).

`beside_curve` and its corner loop are EMBEDCORNER's ground
(`work/embedcorner/`); a reader there that types `Structural` from the
cell's reach is the first place to look.

Banded P2: no reader is shown unsound under it; the one that was is
repaired. P1 the day one is.
