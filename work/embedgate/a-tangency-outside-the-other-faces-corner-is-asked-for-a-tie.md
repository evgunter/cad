---
id: a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie
kind: issue
title: At the proof's tangency the question asks tier 3 for a tie it cannot hold, and refuses
status: open
opened: 2026-12-23
---

## Finding

`held_to_ties` (`crates/topo/src/injective.rs`) asks a tie of tier 3's for every edge that leaves a shared vertex tangent to the other face's surface, whether or not that face fills the surface along the edge's ray. Where it does not, the tangency is the proof's and not the body's: DESIGN `[topology.tiers]`, "A cell is tangent to a separator the proof chose, and shares its leaving ray with no other cell. The body is valid whichever way the cell bends, so tier 3 keeps no fact of it. At the proof's tangency, where tier 3 holds no fact, the two readings are the only ones."

So a face whose edge leaves the vertex along the other face's plane but outside its corner, with no edge of that face on the ray, is not certified by the order-two reading. The pair goes on to the other separators and splits. It is fail-closed: no body is certified wrongly.

No body is measured refusing for it. One that did would need every other separator to fail at the vertex too: a plane through the vertex can usually part two faces that share no ray there.

## Fix

Tell the two tangencies apart where the other face is a plane: `inside_corner` reads whether the ray is in the face's corner, at `f64` today, to choose a refusal and to certify nothing. To drop the tie it would have to certify that the ray is outside the corner, off the enclosures. Build it with a body that needs it.
