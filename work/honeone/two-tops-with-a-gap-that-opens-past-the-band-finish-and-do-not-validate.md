---
id: two-tops-with-a-gap-that-opens-past-the-band-finish-and-do-not-validate
kind: issue
title: Two blocks whose sides open from a touch to a gap past the band finish and split, and do not validate against their own records
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Two blocks side by side in one body, their touching sides 0.5 wide, meeting at
one edge and 12 ε or 20 ε apart at the other. `topo::finish_assembled` returns
the body and `split` cuts it, but `validate_pseudomanifold` with the body's own
records refuses it: `CensusUndecidable`, `ThinInBand`, for the two tops and for
the two bottoms, "they lie on one surface facing the same way, but where their
boundaries meet ... is not decided".

Measured on main at `620512cee1` and on PR 12311 alike, at ε 1e-9, with blocks
0.5 and 20 tall, the first's side starting level with the second's or 1 ahead of
it. It is not the line's wedge reading: the refusal is the two coplanar tops'.
At 40 ε and 200 ε the same body validates. From 0.9 ε to 9 ε some bodies hold no
record, and the check was not asked.

The tops part along a line that opens from nothing to past the band, so where
their boundaries stop meeting has no sharp answer. What is wrong is that the
finish and the check do not agree. Not looked into: whether the finish does not
ask this, or asks it and passes the finding over.

`crates/sweep/tests/two_leaning_blocks_are_split_as_flush_ones.rs` leaves the
check out at its 12 ε poses.
