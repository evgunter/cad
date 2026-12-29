---
id: a-pierce-in-a-flush-pieces-own-face-refuses-as-a-broken-invariant
kind: issue
title: A pierce point inside a face of the piercing operand, where two of its pieces share a face, refuses as a broken invariant
status: open
opened: 2026-12-29
priority: P2
---

Found by BYPIECE, over drawn bricks with whole corners (PR 11130). Each scene
is one run of `topo::boolean_op_with`, shrunk to the fewest bricks that refuse so.

Two bricks of one operand that share a face, against a brick flush with both:

- `[0, 4] × [1, 3] × [1, 3]` met with the assembly of
  `[1, 4] × [0, 4] × [0, 1]` and `[3, 4] × [2, 3] × [1, 4]`;
- `[2, 3] × [0, 3] × [0, 4]` united with the assembly of
  `[3, 4] × [1, 2] × [1, 3]` and `[2, 3] × [0, 4] × [2, 4]`.

Each refuses `ClassificationInvariant { what: "a pierce point lies inside a
face of the piercing operand in the pierced face's tangent plane" }`, whose
text reads as a kernel defect. Beside it, two more states of the same kind, of
unions alone:

- "a vertex at a shared point is the In end of one null edge and the Out end of
  another": the assembly of `[1, 3] × [3, 4] × [2, 3]` and
  `[2, 3] × [2, 3] × [2, 3]`, united with `[2, 3] × [1, 3] × [1, 3]`;
- "a limit, not a broken invariant: two runs tied at one end": the assembly of
  `[1, 2] × [3, 4] × [0, 1]` and `[0, 3] × [2, 4] × [1, 3]`, united with
  `[1, 4] × [2, 4] × [0, 3]`
  (`work/sectarms/two-runs-tied-at-one-end-refuse-where-the-far-ends-read-apart.md`
  is the same text for other scenes).

One solid a side refuses none of these. Not traced.

## Done when

Each scene builds, or refuses for a reason that the scene has.
