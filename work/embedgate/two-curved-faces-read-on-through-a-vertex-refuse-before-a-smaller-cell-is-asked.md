---
id: two-curved-faces-read-on-through-a-vertex-refuse-before-a-smaller-cell-is-asked
kind: issue
title: Two faces read on through a vertex they share alone refuse at once, where off a curved surface a smaller cell might sign the bend
status: open
branch: embedgate/stuck-asks-a-smaller-cell
opened: 2026-12-23
priority: P3
---


## Finding

Read off the code; no body is measured refusing for it.

`first_order` (`crates/topo/src/injective.rs`) refuses a pair at once where both faces are stuck at one vertex (`stuck_together`): each is presented by a curve read on past a vertex the two share alone, so no smaller cell presents it otherwise. The argument is that no arm left signs such a face. The order-two reading at that vertex (`tangent_at`) is one: it signs the curve by the other face's own surface.

It is tried before the refusal, on the cell in hand. Off a plane that is enough: the curve's height is one harmonic, and its bend is one sign over every cell that reads it, short of a quarter turn. Off a cylinder, a sphere or a torus the bend is enclosed by the box of the curve's jets (`Psi::second`), which a smaller cell narrows. A pair whose first cell is too wide for the sign is refused where its halves might certify.

## Fix

Pose it: two cylinder walls that share a vertex alone, each run through it by its rim. If it refuses, split it where tier 3's ties hold one face tangent to the other's surface on one side (`held_to_facts` answers that before any cell is read), and refuse at once elsewhere.

## Bodies (2026-12-23)

Two crossed unit rods, the second cut off flat at the node: `A ∖ B` of `sweep`'s `bisector_nodes` tee. The flat cap is a disc whose rim touches the first rod's wall at the node along the wall's ruling, and bends away inside it. The wall's own corner there turns 270°, so no cell presents it. The bend has one sign only within an eighth of a turn of the node, and the walk's first cell there is wider.

## Fixed (`embedgate/stuck-asks-a-smaller-cell`)

`injective::departure` asks a cell the band's width about the vertex before it takes the refusal (`parted_in_a_smaller`). Where that cell certifies, the pair splits; elsewhere it is refused at once, as before. The narrow cell certifies nothing itself: every certificate is still read on the walk's own cells.

It is asked of any pair stuck together at a vertex it shares alone, and not only where tier 3's facts hold the tangency, as this row proposed. The narrow cell reads those facts itself (`held_to_facts`), so asking first for them would read them twice.

Rows: `presentation_rows/stuck_at_a_vertex_rows.rs`.

It frees two leaning bosses and two leaning holes on a plate, opening at 0.5° to 5.7° from the vertex their rims share (`two_curved_rims_tangent_at_a_vertex_alone`). A yes is no promise that the walk parts the two: `work/embedgate/two-faces-opening-at-a-shallow-angle-from-a-vertex-spend-the-pair-budget-beside-it.md`.
