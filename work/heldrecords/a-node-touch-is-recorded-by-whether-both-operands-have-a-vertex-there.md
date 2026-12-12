---
id: a-node-touch-is-recorded-by-whether-both-operands-have-a-vertex-there
kind: issue
title: A touch at an equal-cylinder node carries a VertexVertex record or none by whether both operands have a vertex there
status: open
opened: 2026-12-10
priority: P3
cost: E
---


Found by review 1 of PR 8825 (TANG U2d, branch `tang/pinch-u2d-star`),
m3. Pinned as found in `crates/sweep/tests/rim_star_nodes.rs`
(`Shape::vertex_vertex`).

## Measured

U2d builds a rim through an equal-cylinder node. Where the result
touches itself or two of its solids touch at the node, the two
vertices there share one point key (DESIGN.md, the finished body: "two
vertices it knows to be one point share a point key, and any other
touch is its contact record"). Whether a record names them as well
depends on whether both operands have a vertex at the node:

- **One operand has one** (the square mouth ∩ a rod through, the foot ∖
  that rod, the rod ∖ the foot, the steep end's differences against a
  rod through): the rod's wall holds the node inside a face, the node
  pass hangs a ring there, and the result carries **no** record.
- **Both have one** (the steep end ∖ a rod over `y ≤ 0` and its
  reverse; the square mouth ∪ and ∩ a foot about `y`): the sweep
  recorded the two rims' vertices touching (a vertex–vertex contact of
  the reduction), `boolean/ops.rs` carries it into the result's records,
  and the output stage keys the pair onto one point by it
  (`ops::record_classes`). The result carries **two** `VertexVertex`
  records, one per node, naming the two vertices on that key.

The second is the boolean's standing convention, not the node pass's:
two boxes touching at a corner (`union` of `[0,1]³` and `[1,2]³`)
carry one `VertexVertex` record the same way.

## The question

The same touch reads two ways by how the operands happened to be
split. Under the DESIGN sentence the shared key states the tie and a
record on it is a second statement. Either the vertex–vertex carry
drops a record whose two vertices the output stage put on one key, or
the node pass's ring cones record theirs too; or the DESIGN sentence is
read to admit both. Which is a records question, so it is filed here.

Done when one reading is decided and the two kinds of node touch read
alike, or the difference is written down as intended.

