---
id: a-slits-parted-end-read-at-two-chart-places-refuses-as-a-self-touching-loop
kind: issue
title: A slit's parted end, one point at two vertices of a cylinder wall's outline, is read at two chart places 2e-15 apart, and the mesher refuses the loop as touching itself
status: open
opened: 2026-12-25
priority: P1
cost: M
---


Filed by SPLICE's span-lies lane, 2026-12-25.

PR 11300 makes it common, since a cylinder's wall takes a slit there. Main draws the two
poses below at ε 1e-6: it leaves the wall unslit, with one edge fewer, and `A ∖ B` meshes at
δ 5e-3 and 5e-2.

## The finding

A block's edge that lies in a cylinder's wall as far as the wall's own seam is cut from it (`A ∖ B`), and the wall's outline carries the slit: down the seam to the slit's end, in to its tip, back out, and on down the seam. The slit's end is two vertices on one point record. Their chart places come from two edges' images, and round apart. The outline's side down the seam then passes through the other vertex's place, and `mesh::tessellate` refuses `SelfTouchingTrimLoop` (`crates/mesh/src/trimmed.rs`, `constrain_boundary`), or `Triangulation`.

Measured at ε 1e-6, δ 5e-3, on `a_wall_slit_along_a_block_edge_meshes` (`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`) with the edge ending 400 of its steps above the rim: the side from `v = 0` to `v = −0.9799522348344356` meets the other vertex at `v = −0.9799522348344336`, both at `u = −2π`. Two of the row's four poses refuse there, `Triangulation`; at 1e-9 and 1.37e-12 all four mesh. With no slit in the wall, as before the parting took a curved face, those two meshed. A slit's body in a further operation refuses the same way at 1e-9 too: 11 of 291 such results of random chains.

The body is sound (tiers 3 and 3′, and its closed-form volume). The refusal is typed, and nothing wrong is drawn. `trimmed.rs`' head says the refusal has no at-rest fixture: this is one.

## What would close it

One chart place for one point record on one side of the seam, as `mesh::walk::pinches` groups the loop's vertices by record already. The row then drops its allowance for the refusal.
