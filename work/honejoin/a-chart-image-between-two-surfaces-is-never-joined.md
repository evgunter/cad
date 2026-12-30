---
id: a-chart-image-between-two-surfaces-is-never-joined
kind: issue
title: The join has no arm for a chart image between two surfaces, so a vertex on a loft cap rim is neither joined nor reported at rest
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by the review of PR 10212, on a rim across a closed wall's seam.
The seam has no part in it.

## What

`topo::boolean::edge_join::joinable` reads a `Chart`-described edge only
where both sides are one surface (`sf == sg`). A loft's cap rim is the
wall's own boundary row: a `Chart` edge between the wall and a plane. A
vertex of valence 2 between two pieces of such a rim answers `Ok(None)`: the
join leaves it, and tier 3's check 11, which reads the same predicate,
reports nothing. DESIGN's maximal edges do not hold there.

## Measured

On main at `70f4e36bee`, ε 1e-6. Three lofts (`sweep::loft_body`: squares of
half-width 1, 1.3, 1; circles of radius 1, 1.3, 1; a square twisted 0.4 rad
over one height) and what a tilted half-space leaves of each. Every edge was
split at 0.37 of its span (`split_edge`, `mint_pcurves`,
`validate_geometric`):

| Edge | Tier 3 |
| --- | --- |
| `Chart`, wall beside a cap plane: 8 on each loft, 4 on each cut one | `Ok(())` |
| `Intersection`, wall beside wall | `JoinUndecidedAtRest` |
| `Intersection`, wall beside the cut plane | `VolumeUncomputable`, on the sub-range trim image |

`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs`
(`a_split_across_the_seam_places_each_childs_row`) pins the first line on a
barrel, and turns when the arm is built.

**Reach.** No finished body holding such a vertex was made, which is why this
is P2 and not P1. Three round trips were tried on the lofts. A notch across
the rim put back, and two halves glued, refuse
(`a-loft-cut-in-two-does-not-unite-again`). A block stood on the cap with an
edge along the rim, then shaved off, refuses `JoinUndecided`
(`a-collinear-edge-pair-on-a-plane-by-spline-pair-reads-a-nan-join-margin`).

## Done when

Two chart images of one iso family of one of the two faces' surfaces are
joined, and check 11 names the vertex where they are not.

## Read 2026-12-26 (nothing run)

The join's restatement leans on the same limit. `joined_spec`
(`crates/topo/src/boolean/edge_join.rs`), in its `Chart` arm, keeps the kept
piece's image and says that no input reaches `Body::reask_chart_on`'s demand
there, because `joinable` takes two images only where both faces are on one
surface key. An arm for two surfaces makes that call live: the joined span
may then be asked for another description, so it needs a row of its own.
The reach is also wider than cap rims: at `Interval` a loft's struts are such
images (`a-loft-describes-its-struts-as-chart-images-at-interval-so-a-split-one-stays`,
P1, whose second fix is this row).

## A finished body that holds such vertices (SECTARMS, 2026-12-28)

This is the reach the row had not found, and why it is P1. A square loft of
half widths 1, 1.2 and 1 at z = 0, 1 and 2 (v-degree 2), united with its own
half beyond x = 0.3, on main at 17b15543f9c and ε 1e-9: the union builds with
[6, 16, 12] faces, edges and vertices where the loft has [6, 12, 8]. Its volume
is right (10.304). The four vertices are at (0.3, ±1, 0) and (0.3, ±1, 2), on
the caps' rims, between two `Chart` pieces of one rim. The loft less a slab
y < 0.2 of itself does the same, [6, 14, 10] for [6, 12, 8], at the right
volume (4.24533).
