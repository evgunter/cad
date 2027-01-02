---
id: a-line-across-two-flat-faces-has-no-name-where-their-edge-is-gone
kind: issue
title: A slab joined with two wedges that touch along a line in its top, one of them flush under it, refuses its names where they run out of the slab's end
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: partorder/line-across-two-faces
---

## What a user meets

The slab is a prism over x in [-1, 5], y in [-0.5, 1], 6 m long. Two wedges touch along
x = 2, y = 1 in its top, C on (2, 1), (1.5, 1.5), (1.5, 0.5) and F on (2, 1), (2.5, 0.5),
(2.5, 1), and both start in the slab at z = 1 and leave its end, for z = 8. The union of
the three refuses its names in every order: "lies on one edge line meeting several faces
across it and no seam" (`SeamVertexShape::LineAcrossSeveralFaces`). The kernel builds
the body. With a wedge through the top, (2, 1), (2.5, 0.5), (2.5, 1.5), in place of F it
is named.

## Why

Read from the refusal, not traced. The vertex is (2, 1, 6), where the wedges' line leaves
the slab's end cap. The slab's own edge between its top and that cap goes through the
point, and none of it is left there: on F's side the top runs on over F, and on C's side
the edge is inside C. So the wedges' edges, one line, meet two of the slab's faces, and
no rule says which one to cite.

By N2 a vertex where two lines meet is an `EdgeCrossing` over both, so the slab's edge
may be the second line, though the result holds no piece of it. Whether the boolean
classified that edge at the vertex, which would give its sense, was not looked at.

## Done when

The union is named, alike in every order of the three, and
`a_flush_wedge_joined_with_the_slab_it_leaves_refuses_its_names`
(`crates/editor-core/tests/two_walls_of_one_tool_that_meet_are_named_as_a_seam.rs`)
turns over.
