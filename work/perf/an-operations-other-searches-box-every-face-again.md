---
id: an-operations-other-searches-box-every-face-again
kind: issue
title: an operation's other searches box every face again
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P0
cost: M
branch: perf/searches-start-at-the-boxes
pr: 11100
---

A finished operand holds its face boxes (`HeldBoxes`,
`crates/topo/src/face_boxes.rs`), and the boolean's crossing sweep and its
point-in-solid questions read them. Other searches of the same operation
read every face's cover again. Their shares of the 99-hole cut's 1,433M
instructions (callgrind, one thread, assertions off, main `880b51a8a4e`;
the shares are the same at 24 and at 199 holes):

| Search | Reads | Share |
|---|---|---|
| the section door | every face of both operands, and their hull | 27.0M, 1.9% |
| check 7's side at infinity | every face of the result | 21.2M, 1.5% |
| the glue door | every face of both operands | 14.6M, 1.0% |
| the section certificate | the same | 14.2M, 1.0% |
| a section's nodes | the same | 8.6M, 0.6% |
| the point touches | the same | 6.2M, 0.4% |

Now the operands' trees are descended together for the pairs whose boxes
meet, and the operation's region is the meet of two held extents. The five
searches of the operands are 0.1M together. The finish makes the result's
boxes when check 7 first asks, and the next operation finds them made. The
cut is 1,356M.

Left as they are:

- check 7's rays, which read every face: a near read answers bodies that
  are refused today for a face far from the ray;
- the sphere extent scan (`sphere_extent_scan`), which decides, and logs,
  each sphere against every face of the other operand;
- `SolidSeparation::of`, which no production code calls, and the census's
  trees, whose boxes are of other classes;
- point questions of one solid or one shell of a body (`SolidFaces::of`,
  `of_shell`), which hold no boxes: the tree is over the whole body;
- the session box (`session_box::in_session_box`), which reads every
  face's cover in the finish, 18M of the same cut: it is a check of each
  face, and belongs to the ones that a result carries from its operand.

Part of `[operations.local]` in `docs/DESIGN.md`.

## Closed

PR 11100. What is left of the glue door is
`a-glued-pair-reads-every-ring-of-its-two-faces`, and the boxes that a
result could take from its operand are
`a-result-boxes-its-operands-unchanged-faces-again`.
