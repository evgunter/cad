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

Tier 3 keeps which side of a face an edge goes to where it leaves a vertex along the face, inside its corner (`Tier3Facts::edges_along`, `EdgeAlongFace`, PR 9885). The embedding question reads such a pair at order two (`injective::tangent_at`, PR 10025) and holds that reading to tier 3's ties of two edges alone (`held_to_ties`). It is not given this fact, so `unread_tangency` refuses the pair at once: `EngineRefusal::TangencyUnread`, naming the vertex and the edge.

Valid bodies are refused for it, which is why this is P1: the clear blades of `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs` (`a_blade_is_refused_at_the_vertex_its_edge_leaves_along_the_floor`) and the quartic of `a_blade_over_a_floor.rs` with its dip clear.

## Fix

- The question's facts of a face carry its edges along a face at each vertex, as they carry its ties.
- `held_to_ties` takes either kind. For an edge with no tie, the reading holds where tier 3 kept the fact for that edge, that end of it and that face, and its side is the side the reading proves. The separator must be the face's own surface, since that is what the fact is about: `outward` is a side of the face's carrier, turned by the face's sense.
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

`injective::Facts::along` carries each kept side at the face's vertices. `held_to_ties` takes one where the edge, its end and the separator's own face are all the fact's, and the side is the side the reading proves; an edge with a tie as well is held to both. `unread_tangency` counts a pair as read by the same three keys.

- **Builds:** the quartic blade with its dip at 30 ε and at 0.2, as built, turned and mirrored, at the three ε (`a_blade_builds_where_its_edge_clears_the_floor_and_not_where_it_comes_back`).
- **Still refused, by the question's own reading:** the dips at 0.3 ε and 3 ε there, and the 0.7 ε and 0.3 ε bumps (`a_blade_that_hugs_the_floor_and_then_clears_it…`), each at the pair budget or the depth floor.
- **An edge lying on the floor** has no side, and refuses `TangencyUnread` as before.

- **A real body it frees:** `a_minted_vertex_on_a_curved_face::a_difference_leaving_a_cusp_beside_a_tangent_box_builds` (census V-TANGENT, red at the three ε), whose planes are tangent to a cylinder at a vertex inside its corner.

**On a curved face** the side is read off a cylinder, a sphere and a ring torus, where `ψ`, tier 3's residual and the chart's normal have one sign (`the_side_a_faces_sense_names_is_the_side_of_its_carrier`). **A cone's is not read:** tier 3's residual is the double cone's and `ψ` one nappe's, and inside the other nappe they are opposite. Its pair is refused as before.
