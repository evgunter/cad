---
id: two-walls-that-touch-along-a-line-from-their-corners-are-unread-at-a-self-touch
kind: issue
title: Two round walls of one solid that touch along a line are left undecided at tier 3′ where corners stand at its ends, and pass where none do
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Finding

Two discs of radius 0.5 and height 1 about (-0.5, 0) and (0.5, 0), each of
two half circles, are united, and then the plate -0.6 ≤ x ≤ 0.6,
-1 ≤ y ≤ -0.4 of the same height joins them: one solid whose two round walls
touch along the line x = y = 0. Measured through public doors at ε 1e-9, on
main at `f2434bd616c` and on PR 11369 alike:

| the discs' corners | order | `validate_pseudomanifold`, on its records |
|---|---|---|
| on the x axis, so at the touch | plate last, either operand order | two `BoundaryCrossesItselfUndecided { why: Curved(Unreadable) }`, at (0, 0, 0) and (0, 0, 1) |
| on the x axis | the plate joins one disc, then the other disc | passes |
| at least and greatest y | any of the three | passes |

**The body is sound, so the gate that passes it is right** and the census is
the one that falls short: the volume is 2.230592 in every row of the table,
and it is the one solid throughout. The census refuses for want of a reading,
and calls nothing wrong.

**The rows that pass do not read this link.** `census::sweep_self_touch_points`
starts from vertices: a recorded touch of a vertex, or two vertices on one point
key. In the rows that pass, the records are of two edges and of the two walls,
no vertex stands at the touch, and the link there is not asked for.

## Trace

At each end of the line stand two vertices, one of each disc.
`Link::planar_of` hands the round faces on, `Link::tangent_of` builds, and the
refusal comes from `link::rest::one_material_tangent`. There each disc's wall is
two quarter sheets either side of its own vertical edge, and those of the one
disc lie to first order on those of the other.

- `second_order::joined` leaves each wall cut, since the other wall ends at the
  ray on a line too (`Bound::kept_with`).
- `second_order::pair` finds a wedge for each two quarters. Its end along the
  line closes as a pinch. Its end along the rims has neither a kept edge nor a
  horn between them, since the void there is open to the space past the flat
  end, so the pair is none.
- The sheets then stay on each other, and `rest::sectors_material` refuses them
  as coincident.

The first step was seen by a print at every other `Curved(Unreadable)` that
`link.rs` and `link/second_order.rs` return: none but `planar_of`'s printed. The
other steps are by reading.

## Repair shape

The two sheets part to second order over the whole half plane but on the line,
which two developable faces keep: the argument that `second_order::kind` makes
for a pinch that is a line. What is new is an end at which each sheet stops on an
edge of its own, along one ray, with the space between them open there. The
argument belongs in `crates/topo/src/link/README.md`, beside the mouths.

P2, as its siblings here are: every operation builds, and only the census on
the result's records refuses. It has to be read before a gate that runs the
census (`work/restfront/a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes.md`).
