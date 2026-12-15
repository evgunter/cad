---
id: the-clearance-means-keeps-its-line-in-three-cases-not-measured-on-a-thin-face
kind: issue
title: The means that does not lay a division point beside a rim's end keeps the line in three cases, none of which folded, all measured on thick tubes only
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [a-thin-torus-less-a-box-folds-past-its-rim-chord, the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound]
---


## The rule this is about

`crates/mesh/README.md`, `[mesh.sizing]`, the boundary clearance: where a first attempt, with every division point laid, holds a triangle wound against the face that joins the boundary point serving for an unlaid node to a point on that node's line, the division point is not laid and the rim's end serves, provided (b) the serving point's edge meets a rim carrying the division point without crossing the line and (c) the piece left stays within the sizing's bound on a rim piece. Elsewhere the line stands.

## What is known

All figures are the implementer's, from the one-division probe (branch `tesslane/lattice-node-out-probe`, commit `8a4c23afb9`), 2026-12-15.

- **The line stands where the edge crosses the line.** 28 records on the 100 control runs: one-rim r 0.1 c 0.54 δ 0.1 (face `8v1`, edges `13v1` and `18v1`, offset ±0.287°, 0.050 tube radii), and the two-rim cells (faces `1v7` and `2v5`; offsets 0 to 1.79°, 0 to 0.62 tube radii). All mesh with no correction round.
- **The line stands where the edge meets no rim carrying the point.** 10 records: cell A (r 0.05, c 0.8798, δ 0.1; face `2v5`, edges `30v1` and `13v7`) and the two-rim cells r 0.1 c 0.8 at δ 1e9, 1 and 0.3 and c 0.85 at δ 0.2 (face `2v5`, edges `9v3` and `26v1`). None of these edges shares a vertex with a rim carrying the point. What each edge is was not traced. All mesh.
- **The bound (c) has never had to forbid.** The count of "(a) and (b) but not (c)" is 0 on every list run. (c) is computed as `sizing::turn_step(sizing::sagitta_step(δ, ρ))` for the carrying rim's radius ρ: the rim's sag step before any ceiling, with the angular cap. It is needed all the same: an earlier trigger without it, which did not lay the point wherever the clearance had left a node out on its line, left a rim piece of 1.1807 steps at two-rim r 0.1 c 0.8 where the cap allows 1.125.
- **One cell of the middle-row kind.** At tube 0.01 with the rim's end 0.076 of a step from the division point, the two first-attempt folds have corners B18, N(−270°, 0°), N(−315°, ±45°): a node of the middle row, where the four other folded cells have B17, N(−270°, 45°), B32 and their mirrors. The rule covers it; it is the only cell of its kind measured.

## Not measured

Every record of the first two cases is on a tube of radius 0.05 or 0.1. The body that would test them on a thin face, a torus of tube radius 0.001 cut twice, is not built today: with the brick's floor at y = 0, 1e-4, 3e-4 or −3e-4 and c from 0.5 to 0.95, the boolean refuses `CurvedPierceUnsupported { operand B, face 3v1 (torus), edge 5v1, band 1e-9/1e-8 }`, on main as well. Whoever lifts that refusal runs these two cases there.

## Done when

The two kept cases are measured on a thin face and either mesh or have a means of their own; and the unit that builds the rule keeps a count of each case in a row.
