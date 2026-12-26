---
id: a-fill-flush-with-the-cut-of-another-piece-is-said-undecided
kind: issue
title: A fill clear of the cut that the same request makes of another piece, or flush with it, is said undecided
status: open
opened: 2026-12-26
priority: P3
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

## Done when

- A chamfer's surface on another piece is read against the fill as a flat face
  of that piece is, and the rows expect nothing undecided.
