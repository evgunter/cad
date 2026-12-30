---
id: a-line-wedge-weighs-a-face-beyond-the-part-beside-the-span
kind: issue
title: A line's wedge weighs a face at its farthest point from the line, also beside a part of the line that the other face does not reach
status: closed
opened: 2026-12-29
priority: P1
cost: M
closed: 2026-12-30
---

`crates/topo/src/wedge_reach.rs` `sheet_run` gives the farthest point of a
planar face from an edge's line, over the whole face. `census::wedge` weighs
the face's sheet at that length. Where the face runs farthest beside another
part of the line than the two solids share, the length is longer than any run
on which the two can meet.

**Example**: two L-plates on the two sides of `x = 0`, 1 tall and 0.02 wide,
each with an arm 1 long and 0.02 tall, one at the seam's foot and one at its
top. The second leans into the first by 12 ε per unit. They lie on each other
over 0.02 alone, where the overlap is 0.24 ε, and the wedges read
`CoincidentWedgesOverlap`. Pinned with that answer in
`census::wedge_run_rows`.

**A short seam that built refuses.** Found by CENSUSREAD's sweep of the lever
(`censusread/leaning-rows`): a seam 0.5 tall, an L beside a wide plate or one
shaped like a gallows, the arms 20 long, the overlap 0.3 or 0.9 ε. Weighed over
the seam's 0.5 it rested; weighed over the arms' 20 it refuses.

The error is on the refusing side: the length is never shorter than the run
that the two share, so no overlap is read as none by it.

**A cut to the span that the two edges share does not mend it**, though this row
first asked for that: in the example both seams run the whole height, so both
arms are beside the shared span, at two different heights.

## Built (2026-12-30)

At a point of the two sheets the overlap is the angle times its distance from the
line, so what counts is the farthest point that both faces have at one height:
the lesser of the two runs at each height, and the greatest of those over the
heights (`geom_brep::extent::shared_run`). At a height a face runs to its farthest
point there, past any notch nearer the line.

- It is asked only where the whole runs do not already say that nothing goes in,
  so whatever rested before rests still.
- It is asked of two flat sheets of two solids off a straight edge. The turn of
  one solid's own two sheets keeps the whole runs.
- Two stretches that share less height than ε are not over each other. Between ε
  and K·ε the bound from above counts them and the bound from below does not, so
  a lean that they decide refuses.
- A curved boundary is read a sixteenth of its span at a time, between its
  cover's near and far ends.

**Where one arm has ended, other readings find what goes in.** A post on an arm
that reaches past the seam's plane at the other arm's height, square, slanted or
leaning, is found by pass 4, each of its four edges through that arm's face, and
by the pair of faces turned the same way (`SameSideInterference`). A post flush
with the arm's side is one face with it, so the line reads it. The row is
`a_post_past_an_arms_end_is_found_by_its_edges_or_by_the_line`.

What changes on a body: the L beside the gallows, 0.9 ε into it over what they
share, was reported as an interference (`TouchInterference`) and is not now. It
is still not recorded as a contact, and the census says that it is undecided:
the two faces are one plane only where the whole of each is within ε of the
other's (`lever-a-declared-pair-by-its-contact-patch-not-both-whole-faces`). A
narrow block beside a wide one ends the same way.
