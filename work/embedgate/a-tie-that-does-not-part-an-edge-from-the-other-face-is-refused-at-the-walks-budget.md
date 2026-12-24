---
id: a-tie-that-does-not-part-an-edge-from-the-other-face-is-refused-at-the-walks-budget
kind: issue
title: A pair whose kept tie parts the edge from the other face's edge but not from the face refuses at the walk's budget, not at the vertex
status: open
opened: 2026-12-23
---


## Finding

At a vertex two faces share alone, an edge of one leaves along the other's plane, tied by tier 3 to an edge of that face. `held_to_facts` (`crates/topo/src/injective.rs`) asks how much of the tie's parting stands off the plane, and refuses to certify where that is not past the band. No smaller cell changes that answer: it is read off the tie and the vertex. The pair still splits, to the walk's pair budget.

Body: `blade_over_an_edge` in `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs`, a blade that hugs the floor for 3 m over a floor cut away along an arc. At a hug of 1e-4 ε and of 0.3 ε it refuses `Budget { Pairs 65,536 }` after 106 s and 107 s (default ε, local, opt 1, before main was merged into the gate). The refusal names the two faces and not the tangency, which is what the user could act on.

Two valid horns are late the same way, measured by the review of PR 10025 (default ε): one whose bend dies after 1 mm refuses after 45 to 70 s, and one whose roof rises 2 ε a metre across gave no answer in 20 minutes. Neither is wrong; each says nothing useful, late.

## Why it is not refused at once

A refusal before the budget must lose no certificate a deeper walk would make (`[ev]` PR 9735). For an edge that runs inside the face's corner there is that argument (`unread_tangency`: no separator signed at order one holds the ray on one side and the corner around it on the other). Here the edge runs along the corner's own edge, and a plane through the ray that leans off the face may part the two at order one, so the order-two reading is not the only one left.

## Fix

Show, or read off the two corners at the vertex, that no plane through the ray parts them, and refuse there naming the vertex and the edge. Then the row that holds both hugs, `an_edge_tied_only_within_the_faces_plane_is_not_certified`, takes a second or two and not the 66 s it takes now, 192 s before main was merged into the gate (slow set, `.config/nextest.toml`). A small pair budget cannot shorten it: import hands back no unfinished body to ask within one.
