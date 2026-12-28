---
id: a-tie-on-an-ellipse-inside-an-edge-is-cut-by-no-reading
kind: issue
title: "Two edges that touch inside both, one of them an ellipse, are refused: the question cuts lines and circles only"
status: open
opened: 2026-12-24
priority: P2
cost: H
refs: [the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point]
---

## Finding

Where two edges of one solid touch at a point inside both, the embedding
question cuts each edge there and reads the pieces. It cuts a line or a circle
only (`census::ties::cut_carrier`, `crates/topo/src/census/ties.rs:664`), so a
touch inside an ellipse is refused at the gate as
`SelfContactUnread { kind: EdgePointOffPlanes }` (`ties.rs:429`).

**The body.** `sweep`'s
`rim_star_nodes::a_rod_on_a_steep_slab_through_the_nodes_builds`, the case "the
steep foot (x), a rod over y >= 0 (y), seams off, as built, x less y", at `f64`
and the default ε. The two edges the finding names:

| edge | carrier | faces | from | to |
|---|---|---|---|---|
| 20v3 | ellipse | plane 1v1, cylinder 9v3 | (-0.92106, -0.38942, -0.77884) | (0.92106, 0.38942, 0.77884) |
| 27v1 | circle | plane 8v7, cylinder 12v1 | (0.92106, 0, -0.38942) | (-0.92106, 0, 0.38942) |

The finding does not say where they touch. The ellipse's plane is `z = 2y` and
the circle's is `y = 0`, so on the unit walls it is a node, `(1, 0, 0)` or
`(-1, 0, 0)`; that is read off the ends above and not traced.

**The gate's tip does not show it yet.** The test stops earlier there, on two
cylinders across a shared edge in "a rod through". It was reached on a local
tree with PR 10363, PR 10402, PR 10175 and one more call of `arc_pencil`, so
the keys are that tree's.

## What a fix needs

`cut_carrier`'s doc names the reason for its limit: two lines or circles tangent
at a point meet nowhere else unless they are one curve, so how they part at the
point is how they part. Two edges on other curves could meet again at their far
ends and close a face there. So an ellipse needs that lune read where the
meeting is tangent. Where the two cross at first order, as these appear to, the
reason does not apply, and what is left is each piece's reading on its faces:
the ellipse's row on its cylinder is no coordinate line of it
(`cut_on_its_face`).
