---
id: an-offset-passes-by-the-faces-it-cannot-show-apart
kind: issue
title: An offset refuses only faces shown to cross, so where the engine cannot decide, or a face is a spline, a body that crosses itself is served
status: open
opened: 2026-12-27
priority: P0
cost: E
---

The public offset doors read the faces of what they made against each other
(`crates/topo/src/faces_moved_apart.rs`), as a draft does. A draft refuses
unless every pair is shown to meet only where it is joined. An offset
refuses only a pair that is shown to cross
(`ReplaceFaceError::MovedFacesMeet`), and passes the others by, unless they
share no edge and a rim of one of the two slid along its wall past its own
middle (`MovedFacesUnread`). The slide of an open arc, as the rim of a hole of
splines has, is not read, and it counts as such a slide where another rim of the
same move is read and slid so:

- a pair with a spline or fitted face, which is not asked. One such pair
  costs the engine up to 17 s, and none of the suite's answered that it
  crosses;
- a pair that the engine neither certifies nor shows to cross within
  `CROSSING_MAX_CELL_PAIRS` and `CROSSING_MAX_CELL_DEPTH`;
- every pair with a curved face, of a body whose rows are not completed or
  that is short of the facts the engine reads (`crate::geometric`).

How often, over the 385 asks of `sweep`'s offset, shell, mitre, torax, taper,
replace, hollow and axial rows at 1e-9 (2026-12-27):

| Passed by | Count |
|---|---|
| pairs with a spline or fitted face | 449 |
| pairs of flat faces whose overlap is in the band or not read | 37 |
| pairs that the engine does not decide | 12, beside 603 it shows clear |
| bodies without the engine's facts | 25 |
| bodies whose rows are not completed | 2 |

A review's fuzz of holes, bosses and notches by an edge has no spline: 771 asks,
362 pairs not decided beside 1,844 clear, 3 bodies without the facts. None of
its answers was wrong.

So an offset can still answer `Ok` with a body that crosses itself there, and
tier 3 passes it. Three such bodies, all served on main before the reading too:

- **A pocket sunk through a hole of splines.** A cube of side 4 with a round
  hole of radius 1 along `x` through its middle, made of splines
  (`sweep::test_support::lofted_cylinder`), and a round pocket of radius 0.5 in
  its top, 0.5 deep over the middle. The pocket's floor moved down by 1.5 to
  3.2 is served, and the pocket and the hole cross. With a round hole for the
  one of splines it refuses.
- **A hole of splines that passes a thin one.** In the wall `x = 4`, a round
  hole of radius 0.1 along `x`, and the same hole of splines leaning to it by
  0.5 or 1 per unit of `x`. The wall moved out until the splines' mouth is past
  the thin one's is served, and the two cross. How far the splines slid is not
  read, and no other rim of the move slid past its own middle. With a round
  hole in the same wall that did, it refuses (`MovedFacesUnread`). Stopped where
  the thin mouth stands wholly inside the splines', the move is served as well,
  and the finish refuses it (`RingInsideRing`).
- **A crossing too small to show.** A ball-shaped void of radius 0.1 that pokes
  1e-7 through a wall that moved in over it, at ε 1e-9.

The other way about, `MovedFacesUnread` refuses right bodies. A thin round
hole that opens into the hole of splines, from the wall `x = 4`, shares an edge
with one of its four walls and not with the others, so it refuses once its rim
has slid past its own middle: 17 of 30 such moves (2027-01-02). Main refused the
same 17 at a corner or an edge.

Asked as a draft asks, the offset and shell rows of `sweep` lost 14 right
answers (2026-12-27): fitted rims, a curved loft's walls, a saddle's fit, a
hollow frustum. They wait on the engine's own rows, as the shell's switch
does (`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`,
whose rows are the first to try again here). The at-rest gate
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`) would refuse the
rest at the finish.

Done when the offset doors ask as a draft does (`Wanted::ShownApart`), and
`Wanted` is gone.
