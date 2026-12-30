---
id: a-round-wall-over-a-ridge-leaves-a-sound-pair-a-crossing
kind: issue
title: A round wall at the point where two edges cross, or an edge touches a round face, leaves a sound pair refused as interference
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [a-point-read-from-some-of-its-faces-can-be-called-a-crossing]
---

## Finding

A block has a round trough of radius 1 along its top, and a void under it whose
ridge touches the trough's bottom from below at one point. It finishes as one
solid, and no record is asked of that touch. It is built by hand: cutting such a
tunnel through is refused, since the ridge touches a round face
(`CurvedPierceUnsupported`). Three tools share nothing with it, and each is said
to interfere (`TouchInterference`), in both orders:

- **a wedge standing in the trough**, its edge along the trough's bottom. It
  crosses the ridge there (`TouchSite::EdgeCross`), and the ridge's own two faces
  hold the trough. The pair is refused beside it, as undecided, for its curved face;
- **a bar in the void**, its ridge along the void's. It touches the trough's
  round face inside both (`TouchSite::EdgeAtFace`), and that face alone holds the
  void. Only a record of that touch has it read; without one the pair is refused as
  undecided, for its curved face;
- **a rod or a ball of radius 0.6 resting in the trough**, with the ridge's touch
  on it on record. The ridge touches a face that bulges, and the trough's wall,
  which bends away between the two, is not read. The review of PR 12297 found it.

The gate reads the last two as the census does (`census::touch_walls`), so with
the touch on record it refuses them too.

Pinned, the ball excepted, by the rows of a suite
(`crates/sweep/tests/a_round_trough_over_a_void_keeps_its_crossing.rs`).

## Where

`census::cells_at::from_every_cell` gathers every cell of both solids for the first,
and `Germ::of_holds` builds no link of a round face beside flat ones
(`CurvedUnread::Unreadable`). The crossing is kept then, and not the curved cause: a
curved cause is held on the touch's record, and would pass an overlap. The other
two are not gathered, and no link could be built of them.

## Repair shape

The link of tangent cones (`Link::tangent_of`) reads round faces beside flat ones
for one solid (`rest::one_material`). Two solids need the same of `rest::meet`,
with its order-by-order reading where the first order ties.

## Why P2

The refusal is loud, and it takes a solid that touches itself at a round wall's
point with a second solid's edge through it. No operation builds one.
