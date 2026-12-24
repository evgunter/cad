---
id: two-curved-faces-read-on-through-a-vertex-refuse-before-a-smaller-cell-is-asked
kind: issue
title: Two faces read on through a vertex they share alone refuse at once, where off a curved surface a smaller cell might sign the bend
status: open
opened: 2026-12-23
priority: P3
---


## Finding

Read off the code; no body is measured refusing for it.

`first_order` (`crates/topo/src/injective.rs`) refuses a pair at once where both faces are stuck at one vertex (`stuck_together`): each is presented by a curve read on past a vertex the two share alone, so no smaller cell presents it otherwise. The argument is that no arm left signs such a face. The order-two reading at that vertex (`tangent_at`) is one: it signs the curve by the other face's own surface.

It is tried before the refusal, on the cell in hand. Off a plane that is enough: the curve's height is one harmonic, and its bend is one sign over every cell that reads it, short of a quarter turn. Off a cylinder, a sphere or a torus the bend is enclosed by the box of the curve's jets (`Psi::second`), which a smaller cell narrows. A pair whose first cell is too wide for the sign is refused where its halves might certify.

## Fix

Pose it: two cylinder walls that share a vertex alone, each run through it by its rim. If it refuses, split it where tier 3's ties hold one face tangent to the other's surface on one side (`held_to_facts` answers that before any cell is read), and refuse at once elsewhere.
