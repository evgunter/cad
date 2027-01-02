---
id: main-red-a-block-on-a-turned-lofts-corner-edge-builds-in-the-order-its-row-pins-as-refused
kind: issue
title: main red, slow set: with the loft first, an operation on a block that holds a turned loft's corner edge no longer refuses
status: open
opened: 2026-12-30
---

`a_block_on_a_turned_lofts_corner_edge_builds_with_the_block_first`
(`crates/sweep/tests/a_block_whose_side_holds_part_of_a_lofts_rim.rs`, slow set)
is red on main at 306c61e4f7e, at ε 1e-9. Its last loop expects a
`BooleanError::Join` of the intersection, the union and the difference with the
loft given first. The first of them that fails the check has no error: it
answers. The three that it asks with the block first hold their volumes.

Not read: which of the three answers, which merge brought it, and whether its
volume is right.

**Done when** the row holds each answer's volume, or its refusal, and
`work/sectarms/a-block-on-a-turned-lofts-corner-edge-refuses-in-one-operand-order.md`
says what is left of it.
