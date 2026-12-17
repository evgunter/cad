---
id: a-curved-zeros-sine-is-read-along-the-cross-column-axis-so-a-steep-edge-reads-a-sine-far-below-its-dihedral
kind: issue
title: A curved zero's sine is read along the presentation's cross-column axis, so a steep edge taken as a graph over U reads a sine about 134x below its dihedral on the turned sliver (also feeds curving)
status: open
opened: 2026-12-17
priority: P2
cost: H
---


## Finding

`present_curved` (`crates/topo/src/injective.rs:10062`) presents a face against a curved shared edge as a graph over one chart axis. It cuts the curve into `PIECES` (`:2802`) and reads the cell's columns across the other axis.
- `sign_on` (`:18680`) then reads the sine a face leaves a separator at along that cross-column axis, not across the edge.
- Where the edge is steep in the chart, the rate along the column axis is far below the dihedral. On the turned sliver (`a_rigid_turn_keeps_a_slivers_volume`, `POSES[0]`, ψ = 1e-5), the cylinder–plane pair reads a sine of about sin ψ = 1e-5 at z ≈ 0.09, where the true dihedral is about 1.34e-3, some 134× more.
- The column choice is fixed by the presentation, so it does not change with the cell's depth.
- `curving` (`:1940`) reads its relative curvature along the same axis (`s.axis()`), so its second-order reading carries the same loss.

Found in `embedgate`'s `departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver` (the two Opus designers' reconciliation, 2026-12-17). There it is one of two loose lower bounds that the run lever multiplies.

## What closes it

The sine, and `curving`'s curvature, are read across the zero, normal to the edge in the chart, or the presentation takes the edge as a graph over the axis it is shallow in. Pinned by the sliver's pair reading a sine within a small factor of its dihedral.
