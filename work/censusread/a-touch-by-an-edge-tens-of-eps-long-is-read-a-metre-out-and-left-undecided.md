---
id: a-touch-by-an-edge-tens-of-eps-long-is-read-a-metre-out-and-left-undecided
kind: issue
title: A sound touch by an edge or on a ledge tens of ε wide is left undecided: the reading mixes scales
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the recheck of PR 11081, whose probe is
`crates/sweep/examples/rsprobe.rs` on `censusread/record-sides-review-probe`:
`rsprobe spike 1 <seed>`, a block with a ledge and a tetrahedron on its tip,
exactly sound, made one body by the kernel's own union.

**Who refuses.** Only the census, on a body that the gate built: every union
below still builds. Its records state every meeting, and before a record was
read for its sides the census took them at their word. Assembled without a
record, such pairs were undecided then too.

**How many.** Unions whose census was clean before (main at the merge into
PR 11081) and is `CensusUndecidable` with it, over seeds 1 to 300 and 50001 to
50300:

| ε | clean before | undecided now | seeds |
| --- | --- | --- | --- |
| 1e-9 | 70 | 6 | 17, 42, 171, 189, 50044, 50184 |
| 1e-6 | 68 | 6 | 17, 42, 171, 189, 50044, 50184 |
| 1.37e-12 | 56 | 3 | 17, 171, 50093 |

**Decided, and no part of this row now: a crossing that a face's plane parts.**
`census::parted_by_a_wall` reads two crossed edges of two solids over the whole
faces beside them. One face's plane, with one solid's two faces behind it and
the other's in front to within the zero band, makes the crossing a rest,
whatever the scale of the edges. It decides 231 and 50162, and the crossing of
`planar_lane_rows::a_ridge_whose_side_goes_away_is_refused_by_its_record`: a
ridge half a zero band under a brick's top, ending 50 ε from the rim that it
crosses. It gives no answer where a depth is in the band or past it, where a
face is curved or no polygon, or at any touch but two edges crossing.

**The causes, as far as traced** (at 1e-9):

- *171.* The tip on the face reads. What does not is the crossing of
  the tetrahedron's lower edge with the ledge's rim, tens of ε from the tip.
  An edge is read both ways for its whole length (`link::cleared_fan`), so its
  ray runs on back past the tip, where it meets the block's top on the bound of
  a wedge, in band. No face beside the crossing parts the two within the zero
  band; why is not traced.
- *42.* Both ends of a tetrahedron's edge 40 ε long, each on the face. A ray
  fixed by so short an edge is read against rays a metre long. Which reading
  refuses is not traced.
- *17.* An edge lies in a face for 137 ε and leaves it over the rim of a ledge
  12 ε wide. It is read at the middle of that stretch, 6 ε from the rim, which
  the band cannot tell from none (`LinkRead::PieceClear`). No scale mends this
  one: the reading has to take the face past the rim into the same link, or
  read the stretch from its ends.
- *189 and the seeds past 50000.* Not traced.

**Tried, and no fix.** Running each edge only to its own ends, and the rays
between as far as the nearer end, decides none of 17, 42, 171 and 231 (before `parted_by_a_wall`): the
crossing's short rays then end within the band of the tetrahedron's faces. It
is also unsound: a block's wall leaning into another by √10·ε at its far
corner then reads as a rest there
(`census::tests::a_wall_rest_off_by_a_band_width_never_rests` goes red). A
rest needs rays that run no shorter than the faces do.

What is asked: seeds 17, 42 and 171 read clean, that row stays green, and
no overlap deeper than the band passes `rsprobe spike` or `prof`, each of
which prints the depth by half-spaces alone.
