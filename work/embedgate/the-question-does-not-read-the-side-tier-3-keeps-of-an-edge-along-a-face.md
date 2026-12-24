---
id: the-question-does-not-read-the-side-tier-3-keeps-of-an-edge-along-a-face
kind: issue
title: The question does not read the side tier 3 keeps of an edge along a face, so a clear blade refuses TangencyUnread
status: open
branch: embedgate/the-question-reads-an-edge-along-a-face
opened: 2026-12-23
priority: P1
---

## Finding

Tier 3 keeps which side of a face an edge goes to where it leaves a vertex along the face, inside its corner (`Tier3Facts::edges_along`, `EdgeAlongFace`, PR 9885). The embedding question reads such a pair at order two (`injective::tangent_at`, PR 10025) and holds that reading to tier 3's ties of two edges alone (`held_to_facts`). It is not given this fact, so `unread_tangency` refuses the pair at once: `EngineRefusal::TangencyUnread`, naming the vertex and the edge.

Valid bodies are refused for it, which is why this is P1: the clear blades of `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs` (`a_blade_is_refused_at_the_vertex_its_edge_leaves_along_the_floor`) and the quartic of `a_blade_over_a_floor.rs` with its dip clear.

## Fix

- The question's facts of a face carry its edges along a face at each vertex, as they carry its ties.
- `held_to_facts` takes either kind. For an edge with no tie, the reading holds where tier 3 kept the fact for that edge, that end of it and that face, and its side is the side the reading proves. The separator must be the face's own surface, since that is what the fact is about: `outward` is a side of the face's carrier, turned by the face's sense.
- `unread_tangency` counts an edge with such a fact as read.
- The carry already matches no face with such a fact at one of its places (`FaceFacts::same_as`), as with a tie.

**What the fact may not be used for.** It states the bend at the vertex and one clear point of the carrier, and nothing of the edge between or after: it may stand in the band for metres, or cross the face, on the way (`EdgeAlongFace::outward`). The order-two reading's own bend over the cell and its depth have to refuse those.

**Rows it needs**
- Certified: a clear blade, as built, turned and mirrored, at `f64` and `Interval`, at the three ε.
- Still refused, by the reading and not for want of a fact: the 0.7 ε and 0.3 ε bumps that then clear (their side is kept); the quartic whose dip is in the band.
- Still refused by tier 3: the hugs.
- The blade that bends through the floor keeps a side too: refused, and not by the fact.
- Mutants: the fact's side ignored; the fact of the edge's other end taken; the fact taken for a separator that is not the face's surface.

## Fixed (`embedgate/the-question-reads-an-edge-along-a-face`)

`injective::Facts::along` carries each kept side at the face's vertices. `held_to_facts` asks an edge for every fact tier 3 kept of its end against the other face (`facts_of_end`): its ties, and its sides off that face itself. An edge is held where some fact agrees with the side proved and none disagrees. `unread_tangency` refuses an edge with no such fact, by the same reading.

- **Builds:** the quartic blade with its dip at 30 ε and at 0.2, as built, turned and mirrored, at the three ε (`a_blade_builds_where_its_edge_clears_the_floor_and_not_where_it_comes_back`).
- **Still refused, by the question's own reading:** the dips at 0.3 ε and 3 ε there, and the 0.7 ε and 0.3 ε bumps (`a_blade_that_hugs_the_floor_and_then_clears_it…`), each by the refusal its row pins. The dips used to refuse at once, for want of a fact. They now walk to the budget, 43 to 84 s a body.
- **Still refused though valid:** a blade whose edge comes back to 10 ε clear of the floor (measured in the PR's review). The walk does not part it.
- **An edge lying on the floor** has no side, and refuses `TangencyUnread` as before.

- **A real body it frees:** `a_minted_vertex_on_a_curved_face::a_difference_leaving_a_cusp_beside_a_tangent_box_builds` (census V-TANGENT, red at the three ε), whose planes are tangent to a cylinder at a vertex inside its corner.

**On a curved face** the side is read off a cylinder, a sphere and a ring torus, where `ψ`, tier 3's residual and the outward normal it read the bend against have one sign (`the_side_a_faces_sense_names_is_the_side_of_its_carrier`). Bodies: the blade over a floor on a ball and on a ring, each bulging and sinking (`a_blade_builds_over_a_floor_on_a_ball_or_a_ring`).

**A cone's side is not read:** tier 3's residual is the double cone's and `ψ` one nappe's, and inside the other nappe they are opposite. A side not read says nothing. An edge a tie holds stays held beside it (`a_blade_on_a_cones_ruling_is_held_by_its_tie`), and an edge with no other fact is not held.

**Not built: a row at `Interval`.** The body rows are imported files, which are read at `f64`; the question itself reads every body on enclosures. What it would add is tier 3 keeping the side at `Interval`, which `edge_in_corner::rows` reads there, and the finish of such a body (`no-body-at-interval-holds-an-edge-along-a-face`).
