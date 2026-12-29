---
id: some-pairs-no-direction-parts-are-still-searched-to-the-end
kind: issue
title: Some cell pairs that no direction parts are still searched to the end
status: open
opened: 2026-12-29
priority: P3
cost: E
---

## Finding

At the depth budget a cell pair that the five directions leave open is searched
for a better one (`searched_separation`, `crates/topo/src/clearance.rs`), about
95 directions and 0.2 ms a pair that has none. Two near points answer most such
pairs first (`show_no_gap`, `crates/topo/src/clearance/near_points.rs`, PR
12148). Three kinds still go through the whole search in vain. Counted over the
fast sets of topo, mesh and sweep on the at-rest gate's sixth merge with main,
`f64` bodies:

| kind | in vain at ε 1e-9 | at 1.37e-12 |
|---|---|---|
| two carriers' cells, no near points found | 43,519 of 296,556 | 111,336 of 427,825 |
| two spline cells, by their nets | 14,242 of 14,242 | 2,888 of 2,888 |
| two plane faces' parts | 104,929 of 107,835 | 51,674 of 189,312 |

- **Two carriers' cells.** The points are projected to and fro, 8 times at most.
  Where two carriers are all but tangent and come nearest far from both cells'
  middles, each projection moves the points by little, and they do not get there.
  A step along the way the last ones went, or a start at each corner, may.
- **Two nets.** A net takes no witness. A point of the restricted patch lies in
  its hull, so one could.
- **Two parts.** In the one test looked at
  (`a_near_tangent_two_run_pierce_builds_with_edges_in_band_only_at_its_copies`,
  most of the 1e-9 count) 53 pairs of 53 stand apart, by about 700 ε, along a
  direction the search steps past. They have no witness, and rightly: they need
  the direction, which is a change of its own.

## Done when

Each kind is answered without the whole search, or is measured to cost nothing
on the tests that matter.
