---
id: a-spline-walls-row-and-its-corners-depth-are-conceded-an-epsilon-each
kind: issue
title: A spline wall's own row and the depth at its corner are conceded an ε each beside the pair's spread
status: open
opened: 2026-12-28
priority: P1
---

## Finding

`crates/topo/README.md` ("A side is read at the order of contact") gives a pair one distance within ε. Three readings each decide a distance of their own, and may meet at one point beside the end of a spline wall's edge:

| Reading (`crates/topo/src/injective.rs`, `injective/wall_row.rs`) | What it concedes, within ε |
|---|---|
| `wall_row::departs` | How far the other face's plane stands off the wall's image of the edge, and that image off the stored edge, the two summed |
| `corner_depth` or `contact_depth`, at a corner of the wall read at order two | How deep the wall dips past the plane beside the corner, with the corner's own place |
| `one_spread` | How far the two faces' images of what they share lie past each other. A side read by its row alone has no value there, so nothing is held |

So a wall could stand past the plane by its row's ε and by a dip's beside it. Read off the code by the wall-row lane and this one (2026-12-28). **No body or pose is known that has two of them at once**, and nothing was measured.

## Next

Build the pose first: a spline wall whose row is off its stored edge, with a corner at that edge's end that is tangent to the plane. `Asked` in `injective/wall_row/rows.rs` holds the row's two terms by hand, and has no corner. If it certifies past one ε, `wall_row::departs` hands out what it concedes, and the reading of the wall's corner takes it as what it adds to the depth (`beside_contact_and`).
