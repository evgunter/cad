---
id: the-census-leaves-a-rod-resting-in-a-bore-undecided-at-every-turn
kind: issue
title: The at-rest census leaves a rod that touches a bore's wall undecided at every turn, though the union is right
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A rod of radius 0.5 in the bore of radius 1 of a revolved tube, touching its wall along a ruling
(`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`,
`a_rod_in_a_bore_answers_by_the_turn_of_its_touching_ruling`). The union is two solids of the right volume, tier 3
clean, with the walls' face-face record and an edge-face record of each rim. `topo::validate_pseudomanifold` over the
body and its own records leaves three pairs `CensusUndecidable`, by `MayOverlap`, at every turn, and six at the two turns
at which a seam lies on the ruling. It contradicts nothing.

Main says the same at the turns that it builds (16 to 29, 0 and 15), measured with the glue door's question off. The
Boolean's own door gates at tier 3 alone, so the result is handed out all the same.

**By reading, not run:** each wall is two half-faces, so three of the four pairs hold no point of the ruling. The glue
door parts such a pair by a direction (`census::faces_parted`). Why the census's own reading of them does not was not
looked into.

**Closes when** the row above asks that the check pass, at every turn.
