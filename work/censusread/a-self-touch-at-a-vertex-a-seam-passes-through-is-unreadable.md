---
id: a-self-touch-at-a-vertex-a-seam-passes-through-is-unreadable
kind: issue
title: Tier 3′ answers BoundaryCrossesItselfUndecided (Curved(Unreadable)) where a solid touches itself at a vertex a seam passes through: a rod in a bore, both as extruded
status: closed
closed: 2026-12-23
branch: embedgate/joined-across-a-seam
opened: 2026-11-30
priority: P2
cost: M
---


Found by the first review of PR 7886 (TANG U2b) and pinned by its fix
pass.

**What.** A unit rod about `y` over `[−3, 3]` united with the brick
`[−2, 2]³` bored by a unit rod about `z`, every operand as extruded, so
all four seams pass through the section's nodes `±x̂`. Since U2b the
union builds, at its closed form (`64 − 4π + 6π − (4π − 16/3)`), one
shell touching itself at both nodes. `validate_pseudomanifold` on the
result's own contact records answers, in both operand orders:

```text
BoundaryCrossesItselfUndecided { witness: "(1.0, 0.0, 0.0)", why: Curved(Unreadable) }
BoundaryCrossesItselfUndecided { witness: "(-1.0, 0.0, 0.0)", why: Curved(Unreadable) }
```

With each operand turned about its own axis, the seams off the nodes,
the same union passes tier 3′
(`sweep/tests/bisector_nodes.rs`,
`a_rod_against_a_bore_builds_every_operation`): there each cone at a
node holds two arcs, here it holds a seam beside them. The reader is
`crates/topo/src/census/self_touch_curved.rs`.

**Pinned at** `sweep/tests/bisector_nodes.rs`,
`a_rod_in_a_bore_as_extruded_builds_and_its_union_passes_tier_3_prime`,
which asserted exactly these two findings, and now asserts that the union
passes.

**Not known.** Whether the self-touch is one the reader should read
(the two cones' material is apart there, as in the seams-off pose), or
one the boolean should refuse typed before finishing. The body passes
the at-rest gate either way; only the record-side check finds it.

Done when: the union passes tier 3′ in the pinned row, or the boolean
refuses it typed, and the row is re-pinned.

## A second pose (2026-11-30, branch `tang/ball-on-brick-pole`)

The unit ball about the origin, poled `+y`, united with the brick
`[−2, 2] × [−3, −1] × [−2, 2]` carrying a post `[0.3, 0.6] × [−1.5, −0.5]
× [0.3, 0.6]` that pierces the ball: one solid, touching itself where
the ball's pole `(0, −1, 0)`, the end of its seam meridian, rests on the
brick's top face. The union builds in both orders with the pole's
vertex–face record, and `validate_pseudomanifold` answers exactly

```text
BoundaryCrossesItselfUndecided { witness: "(0.0, -1.0, 0.0)", why: Curved(Unreadable) }
```

With the ball poled along `(1, 2, 3)`, the touch inside its face, the
same union passes tier 3′ on a face–face record. Without the post the
ball and the brick are two solids and the pole's record passes. Pinned
at `sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs`,
`a_crossing_beside_a_touch_at_the_pole_builds_and_its_pinch_is_unread_at_rest`.

## 2026-12-10 — a rim through one node touching itself (TANG U2d, review 1 of PR 8825, m4)

A self-touch with no seam at it reads the same way. A unit rod about
`z` ended by a plane whose rim passes `+x̂` alone, its tangent there
turned in the walls' tangent plane (`rim_star_nodes::turned_end` at
`(b, c) = (−0.3, −1.2)`), less a unit rod about `y` over `y ≥ 0`, or
less a rod about `y` kept above `z = −1.5y`, the end first: one solid,
tier 3 passes; at `+x̂` two vertices (valence 3 and 4) on one point key,
one `VertexVertex` record naming them; at `−x̂` one vertex of valence
4. `validate_pseudomanifold` on the result's own records answers only

```text
BoundaryCrossesItselfUndecided { witness: "(1.0, …, …)", why: Curved(Unreadable) }
```

as built and re-posed. With the rim's tangent along `ŷ` (`c = 0`) the
same cells pass 3′. Pinned as found in
`crates/sweep/tests/rim_star_nodes.rs`,
`a_rim_through_one_node_touching_itself_passes_tier_3_prime`. The
reverse (rod ∖ end) is two solids, valence 2 and 3 on one key, at the
cross-solid frontier
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).

## Two more poses: a rim at a node beside a seam (TANG U2e, 2026-12-10)

With a seam at a node beside a rim built (branch `tang/pinch-u2e-seam`),
two self-touches the seams-off pose reads at tier 3′ answer exactly the
two findings above, at `±x̂`, in both operand orders, as built and
re-posed, every rod as extruded:

- a mouth cut at `z = y/2` (a slab less a unit rod about `z`) united
  with a unit rod about `y` through: one solid touching itself at both
  nodes, two valence-2 vertices (off the seams' edges) on one point key
  per node and their vertex–vertex record;
- the foot on a slab at `z = 2y` less a unit rod about `y` over `y ≥ 0`:
  the same at both nodes.

With the seams off the nodes the first passes tier 3′, and the second
has no vertex left at either node. Pinned in
`sweep/tests/rim_star_nodes.rs`, `unread_at_seams`.

## 2026-12-23: a seam is read across, and a running sheet cut (EMBEDGATE)

At each of the rod-and-bore nodes the seam cuts one side of the lens that
the other side holds whole, so no two sectors held one wedge and the sheets
refused as lying on each other. `second_order::joined` reads the two sides
of a seam as the one sheet they are, by their surface key and sense. The
rod in the bore passes tier 3′, and so does the mouth united with the rod of
TANG U2e above.

The rim through one node had another cause: the end's wall runs on past the
rod's edge at a direction its fan held no ray for, so the lune between them
was not found. `second_order::held` cuts the fan there. With the seams at the
nodes the rod's seam also leaves along that edge, and `joined` reads across
it. It passes tier 3′ both ways.

The two left have rows of their own:

- the foot less the rod of TANG U2e:
  `a-pair-with-a-mouth-on-each-sheet-is-unread`;
- the ball at its pole:
  `two-whole-tangent-planes-on-one-plane-refuse-though-their-bends-part-them`.
