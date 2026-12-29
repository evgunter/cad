---
id: a-recorded-rest-on-a-spline-wall-is-excused-whole-though-the-wall-may-cross-itself
kind: issue
title: A recorded rest on one spline surface answers for the whole face pair, though the surface may cross itself elsewhere in the two faces
status: open
opened: 2026-12-29
priority: P2
cost: E
---

Found by SPLICE's rest-pair lane
(`work/splice/a-rest-pair-on-a-carrier-that-crosses-itself-is-taken-for-a-touch.md`),
**by reading. The poses tried refuse.**

Two faces on one surface touch and never cross only where the surface does not
cross itself, and a spline may. Two arms of the census at rest take it that they
do not cross:

- `one_side` (`crates/topo/src/census.rs`) answers `Clear` for a pair on one
  carrier whose senses are opposed, for the two searches of same-side pairs.
- a recorded face pair is confirmed by its area (`confirm_patch`,
  `pair_region_verified`), and the cross-solid proximity arm then leaves the pair
  out whole (`declared.faces.contains`). Two faces that rest over one part of the
  chart and cross in another would be excused of the crossing.

`census::one_carrier::stand` does ask (`may_cross_itself`), and leaves two spline
faces undecided.

**What was tried**, at 1e-9: the two legs of the wall that crosses itself, one
solid each, and a leg beside the block that the other leg was cut from
(`crates/step-import/tests/a_wall_that_crosses_itself_is_no_touch.rs`), each pair
put in one body with no record. Both refuse `CensusUndecidable { MayOverlap }`
on the faces about the crossing. With opposed walls that cross in a closed curve,
one solid's material lies in the other's beyond the two faces, so the containment
and the pierce arms have something to find. That is why it is not P0. It is an
argument and not a proof, and no record was tried.

**Owed**: a pose with a recorded rest over a part of the wall, and a crossing
elsewhere in the same two faces. If it passes, it is P0. The cure is at hand:
the glue door asks `crate::one_sheet::keeps_to_one_sheet` of the surface, and
refuses where it is not shown. `confirm_face_pair` can ask the same.
