---
id: a-toruss-corner-that-never-leaves-the-band-is-read-as-a-sliver-at-a-vertex-alone
kind: issue
title: At a vertex the pair shares alone, a torus's corner whose wall comes back over its meridian within the band is read as the sliver between them
status: closed
opened: 2026-12-28
closed: 2026-12-29
pr: 10438
priority: P2
cost: E
---

## Finding

PR 10586's reading (`vertex_corner_in`, `crates/topo/src/injective.rs`) reads a
meridian and a spiric at a vertex shared alone as a quadrant, by the sign at which the
wall leaves the line, held against no band. A hair before an equator the wall is back
over its meridian within the band, and the sign then reads the sliver between the two
where the face is all the rest. The loop as stored crosses itself there.

**What main answered before PR 10438** (`0a429e6f53`): the torus `R = 2`, `r = 0.5`, a plane 1.2 off its
axis, both edges 0.4 rad long and leaving up, against a wedge of the cutting plane that
the spiric runs on into, sharing the vertex alone. The neighbourhood of the vertex,
1e-2 rad either way, is split until each pair is apart, certified or 42 cuts deep.

| short of the inner equator | widest gap | ε 1e-9 | ε 1.37e-12 | ε 1e-6 |
|---|---|---|---|---|
| 1e-7 rad | 4e-15 m | no cell read | no cell read | no cell read |
| 1e-6 | 3e-13 m | no cell read | no cell read | no cell read |
| 1e-5 | 3e-11 m | **read as the sliver** in a few of the deepest cells | no cell read | no cell read |

**No pair whose faces cross there was certified**, at any of the three ε: the cells
that hold the crossing go to the floor unsigned. At ε 1e-6 the search stopped at 12,000
pairs, so there it is a part of the neighbourhood.

**No body was found that has the corner.** An elbow and a straight leg cut across
their joint, the vertex 1e-7 to 1e-2 rad short of an equator (all but one lean at the
outer one): up to 1e-5 the cut snaps onto the joint's own vertex, and from 1e-4 the op
refuses.

## What closed it

PR 10438: `vertex_corner_in` asks `stands_clear`, whether the curve gets past the band
off the line before it turns back, and such a corner is `Structural`. Its rows are
`wall_corner_alone_rows::a_wall_back_over_its_meridian_within_the_band_is_read_on_no_side`
and `a_corner_within_the_band_is_refused_with_no_cell_cut`.

