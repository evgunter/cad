---
id: the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads
kind: issue
title: The carry's face comparison (carry::same_face) is a hand-kept second list of what the embedding question reads, and carry::boundary_of a third walk of a face's boundary; a new input to the question makes the carry unsound with nothing red
status: open
opened: 2026-12-06
priority: P1
cost: M
refs: [a-finish-carries-the-embedding-facts-of-unchanged-face-pairs]
---


## Finding

Both reviews of PR 8519 (`embedgate/carry`, frozen head `151e0ce045`,
2026-12-06) read it, one as a style finding (likely), the other through
its soundness claim.

`crates/topo/src/carry.rs` `same_face` decides that a face pair's
embedding fact may be carried by comparing, field by field, what the
question reads of the two faces: surface and sense, each loop's edges
(carrier, range, direction, pcurve row, joint, start point), and tier
3's facts on that boundary (class, edge run, vertex run, singular
vertices, ties). What the question actually reads lives elsewhere:
`clearance::boundary_of` and `window_of`, `injective::Facts::of`, and
`Sweep::run`. Nothing ties the two lists. A reader that starts to read
a new field (a new tier-3 fact, a face attribute, the loop role, which
the review found `boundary_of` reads and `same_face` did not compare)
leaves the carry comparing too little, and no test goes red: the carry
silently keeps a fact the question would now answer differently.

`carry::boundary_of` is also a third walk of a face's boundary beside
`clearance::boundary_of` and `cover::bounded_side_loops`.

## The class

The same shape anywhere a cache or memo keys on "the inputs" by
listing them by hand beside the function that reads them. The fix
direction is one source: the question's input built as a value (or
keyed by a digest the question itself defines), and the carry
comparing that value.

## Read 2026-12-26 (nothing run)

Is the carry on main? No. There is no `crates/topo/src/carry.rs` in this checkout, and the only
`fn same_face` under `crates/` is a test helper in `crates/sweep/tests/one_region_rows.rs`. So nothing on
main carries an embedding fact by a hand-kept list today. The finding is about the carry's branch (PR 8519),
and the one-source fix can be made there before the carry lands, with no caller on main to move.
