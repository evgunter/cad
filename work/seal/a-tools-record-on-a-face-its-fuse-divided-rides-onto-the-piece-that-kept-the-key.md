---
id: a-tools-record-on-a-face-its-fuse-divided-rides-onto-the-piece-that-kept-the-key
kind: issue
title: A record between a tool's fused and standing solids rides onto whichever piece of a divided face kept its key
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by inspection of `crates/topo/src/boolean/material.rs`, 2026-12-25.
Nothing was run, and no fixture was built.

## What

A cut by a tool whose solids rest on each other fuses the solids that rest,
and carries a record between solids that stay apart onto the fused material
(`Through::onto_material`, `material.rs:699`). Its doc says a record refuses
`ToolSeatUnread` where a cell of it "is no one cell of the material: the
fold divided or consumed it".

The code refuses only a cell whose key is gone. It inverts `self.faces`
(`:714`), which maps the piece of a divided face that kept the tool's key
back to that face. The pieces the union minted are in `self.pieces`, which
`onto_material` never reads. So a record on a divided face lands on the
piece that kept the key, wherever the touch is. An edge the union split
looks the same: the piece that kept the key is in `self.edges`, the others
only in `self.hops`.

## A tool that should reach it

Three solids: a plate; a bar resting across the plate's whole top, so their
union divides the top into two pieces; and a wedge or spike resting its
point on the plate's top to one side of the bar. The plate and the bar are
one fused group. The spike stands apart, and its vertex-face record with the
top rides (`nary.rs:1586`).

If the spike is over the piece the union minted, the record is placed on the
other piece. `material::assembled` finishes the body with that record, and
the finish asks each record for its witness (`census.rs`, `confirm_records`),
so the expected result is a `ResultInvalid` on a sound tool, naming neither
the tool nor its record. With the spike on the other side of the bar the
same cut builds. No wrong body is expected. All of this paragraph is by
reading, and which side keeps the key was not worked out.

The pinned rides, `a_piece_touching_the_seats_plate_at_a_line_or_point_rides_its_record`
(`crates/topo/tests/a_vertex_through_a_declared_seat.rs`), use a bolt that
divides no face, so they do not cover it.

`a-cut-by-a-tool-whose-pieces-also-meet-at-a-line-refuses` is the record
inside one fused group. This one is between a group and a solid outside it.

## Done when

The three-solid tool above is cut with the spike on either side of the bar,
and both sides give the same answer: the record placed on the piece that
holds the touch, or, as the doc says today, `ToolSeatUnread` naming it.
