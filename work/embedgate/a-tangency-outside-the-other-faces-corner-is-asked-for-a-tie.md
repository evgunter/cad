---
id: a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie
kind: issue
title: At the proof's tangency the question asks tier 3 for a tie it cannot hold, and refuses
status: open
opened: 2026-12-23
priority: P1
---

## Finding

`held_to_facts` (`crates/topo/src/injective.rs`) asks a tie of tier 3's for every edge that leaves a shared vertex tangent to the other face's surface, whether or not that face fills the surface along the edge's ray. Where it does not, the tangency is the proof's and not the body's: DESIGN `[topology.tiers]`, "A cell is tangent to a separator the proof chose, and shares its leaving ray with no other cell. The body is valid whichever way the cell bends, so tier 3 keeps no fact of it. At the proof's tangency, where tier 3 holds no fact, the two readings are the only ones."

So a face whose edge leaves the vertex along the other face's plane but outside its corner, with no edge of that face on the ray, is not certified by the order-two reading. The pair goes on to the other separators and splits. It is fail-closed: no body is certified wrongly.

Valid bodies refuse for it. The carry lane measured them with an untied edge owing nothing (`fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, cause 1): all 4 pairs of `a_plane_tangent_to_a_two_arc_holes_rim_splits_sound` certify, with 4 of `a_tilted_dipping_round_meets_the_slab_in_its_closed_form` and 7 of 8 of `a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`. There a plane face's edge runs straight through the vertex: one half is tied to a wall's rim, and the other leaves along the wall's surface but outside its face.

## Fix

An untied edge whose ray is outside the other face's corner owes no tie: it is the proof's tangency. "Outside" then lets a pair certify, so it is decided off enclosures, on a curved face as on a plane one, and an undecided ray refuses. `inside_corner` reads it at `f64`, on a plane alone, to choose a refusal, which is not enough. Must refuse: a ray inside the corner by a little, one along its rim, and one undecided.
