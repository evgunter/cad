---
id: a-self-touch-at-a-vertex-a-seam-passes-through-is-unreadable
kind: issue
title: Tier 3′ answers BoundaryCrossesItselfUndecided (Curved(Unreadable)) where a solid touches itself at a vertex a seam passes through: a rod in a bore, both as extruded
status: open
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
`a_rod_in_a_bore_as_extruded_builds_and_its_unions_self_touches_are_unread`,
which asserts exactly these two findings and nothing else on the union.

**Not known.** Whether the self-touch is one the reader should read
(the two cones' material is apart there, as in the seams-off pose), or
one the boolean should refuse typed before finishing. The body passes
the at-rest gate either way; only the record-side check finds it.

Done when: the union passes tier 3′ in the pinned row, or the boolean
refuses it typed, and the row is re-pinned.
