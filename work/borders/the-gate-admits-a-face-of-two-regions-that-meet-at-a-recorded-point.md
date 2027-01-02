---
id: the-gate-admits-a-face-of-two-regions-that-meet-at-a-recorded-point
kind: issue
title: The gate admits a face of two regions that meet at a recorded point, and only the mesher finds it
status: open
opened: 2026-12-29
priority: P1
cost: M
---

`docs/DESIGN.md` `[topology.tiers]`, *One region per face*, says that a face's
boundary bounds one region. The validator does not hold a face to it at a point where
one cycle touches itself. `Arm::two_cross` (`crates/topo/src/loop_crossing.rs`) calls
a meeting a touch where the two sectors lie apart *or* where the two voids do, and
the gate passes a touch that a record names.

The booleans no longer make such a face where it is planar (`boolean/cut_apart.rs`), so
what is left is a body from elsewhere: an import, or a curved face
(`a-curved-face-cut-apart-at-a-point-stays-one-face`).

## The rule, per cycle

Two passes of **one cycle** of the surface boundary meet at a point. Draw them as two
curves that touch there. **Where the face lies between them**, above the point and below
it, the point alone joins its two parts: two regions. **Where what is not face lies
between them**, and the face beyond each, the two parts touch, and what joins them lies
elsewhere: one region.

In the code's words, each pass read alone has a *sector*, the side of it that the face is
on, and a *void*, the other side. A pass knows nothing of the other pass, so with the face
between them each sector takes in the other pass and all beyond it: the sectors overlap,
and the voids are apart. That is a touch and no crossing: at a crossing neither pair is
apart.

| beside the point | what it is | verdict |
|---|---|---|
| the sectors apart, the voids not | an arm's tip on its own slab; a hole pinched to two holes | one region: a touch, as today |
| the voids apart, the sectors not | an outline drawn in to a point; a hole closed round an island | **two regions: refuse, recorded or not** |
| both apart | two half-discs back to back, a run of two edges | one region: a touch, as today |
| neither apart | the parts overlap | a crossing, refused today |

It reads alike for an outline and for a hole's cycle, and needs no word of which the
cycle is. Between **two** cycles (a hole and the outline, two holes), a meeting has the
voids apart always, and check 9's ring arms refuse it already.

`loop_crossing::cuts_apart` is the reading, and the booleans ask it.

This changes what the clause decides (a *touch* today is either kind), so the PR waits
for Ev, with the clause's new wording. Ev's yes in PR 9726 listed three shapes as built
on purpose and passed by the gate (a face drawn in to a point where a vertex rests on
an edge, a keel's tip, a rod bridged onto a plate). The shapes stay valid; each is one
face more.

## Rows that pin the opposite

- `crates/topo/src/loop_crossing_rows.rs`: `a_vertex_on_an_edge` ("the notch"),
  `two_interiors_tangent` ("the voids"), `the_census_finds_each_touch` ("the notch").
- Right as they are, and to stay: `a_holes_loop` ("the hole's notch", read on the
  square's own face; the face that covers the hole is the notch as an outline, and is
  to refuse), and "the tip", "the lobes" and "the foot" of the rows above.
- To be read again under the rule: `the_void_and_material_pinches_read_alike_at_every_pose`.

## Done

When a body with such a face refuses at the gate with a sentence of its own, whether or
not its touch is recorded, and the clause says so with Ev's yes.
