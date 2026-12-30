---
id: a-fill-flush-with-the-cut-of-another-piece-is-said-undecided
kind: issue
title: A fill that is clear of another piece, or flush with it, because of a cut in the same request is said undecided
status: open
opened: 2026-12-26
priority: P2
cost: M
---


## Finding

An L's concave edge chamfered at 0.5, and a block in its corner whose own
edge there the same request chamfers by as much: the fill and the cut lie on
one plane, the two pieces rest on each other along it, and the records say so.
Each piece blended alone and then assembled says nothing else. The blend also
says that it did not decide whether its fill reaches the block. It says so too
of a block that rests on the L's wall from y = 1.3, whose own edge there goes by
as much: its cut runs parallel to the fill's face, 0.2 off it.

Where the request blends both pieces, the reach reads this band's box against
the other band's surface and notes the pair undecided unless it is certified
clear (`crates/sweep/src/blend/reach.rs`, the loop over the request's other
chains): it does not ask on which side of that surface the fill lies, as it
does of a flat face (`blend/reach/beside.rs`).

The rows that hold it today: `two_pieces_cut_alike_rest_on_each_other` and
`a_rest_that_the_request_itself_takes_out_of_the_fill_is_in_no_fill`
(`crates/editor-core/tests/a_blend_over_an_assembly_is_each_pieces_blend.rs`).

**The other piece need not be cut** (2026-12-29, PR 11327).
An L's concave edge and the two edges of its top that meet it, all chamfered at
0.2: a corner with one fill and two cuts. A block on the crease's wall at x 1 to
1.02, y 1.01 to 1.02, z 0.95 to 0.97 is in the air, since the cuts took the fill
away there. The blend says it did not decide, and the assembly says nothing. Of
90 random scenes at such corners 26 say so, each of a block that is clear. The reach
reads the fill without the cuts at its ends, and what is certain is then looked
for on the other piece alone (`added_material`, `crates/sweep/src/blend/surgery.rs`).
The row that holds it: `a_piece_on_a_wall_by_a_mixed_corner_is_in_the_fill_that_is_left`.

**A fill of the other piece is not read by its side either.** Two L's stacked,
both creases chamfered in one request: the two fills are flush, the blend says
one pair undecided, and the assembly says nothing.

## Done when

- A chamfer's surface on another piece, a cut or a fill, is read against the fill as a flat face
  of that piece is, and the rows expect nothing undecided.
- The fill at a corner is read with what the request's other bands take of it.
