---
id: a-tool-of-two-wedges-on-a-bodys-contact-line-refuses-its-in-face-piece
kind: issue
title: An op whose first operand is two wedges on one line, against a wall and a wedge there, refuses a piece that a face holds as a broken invariant
status: dispatched
opened: 2027-01-02
priority: P1
cost: M
branch: cleavetail/two-wedges-in-face-piece
---

Found while measuring PR 11429 with its reviewer's random families, and on main
f563aab9b16 as well. At ε 1e-9, `f64`.

`ClassificationInvariant { what: "a piece a face holds ends at a vertex no record places
on the face" }` (`settle_pieces`, `crates/topo/src/boolean/reduce.rs`): an edge of one
operand lies in a face of the other, and the reading that places the edge's pieces
finds no record that puts a piece's end on the face. It reads to a user as a fault of
the kernel's.

**How often.** On main, 147 of 4,674 ops of the family of wedges on one line of a wall,
42 of 2,970 where a part is shifted a few ε off the line, and 95 and 57 of about 2,200
each where an operand is grafted together. Its operands are finished bodies with every contact
recorded, in the first two.

**One scene** (`line`, seed 12, at rest). Each wedge is a prism over a triangle with a
corner at the origin.

- `B`, by a union: the block `-1.6 ≤ x ≤ 1.4`, `-1.7 ≤ y ≤ 0`, from `z = 0` up to the
  line from `z = 0.974` at `x = 1.4` to `1.029` at `x = -1.6`; and the wedge to
  (-0.10044697913205364, 0.8017720830340498) and
  (-0.5997238400687648, 0.2802156747392593), `z` 0 to 1.
- `T`, by a union: the wedge to (0.30161446599621505, 0.350625568923162) and
  (0.4436926246047245, 0.7598869149499796), `z` 0 to 1; and the wedge to
  (-0.5826110636018699, -0.21949901745699962) and
  (-0.36479249207630654, -0.6172301481490666), `z` 0.4 to 1.

`T ∪ B`, `T ∖ B` and `T ∩ B` refuse so. `B ∪ T` and `B ∩ T` build, and `B ∖ T` refuses
`EdgeInFace { gap: AtACrossing }`, a limit. So the order decides it: the 147
ops of `line` are 49 scenes, each with its three ops that have `T` first and none that
has `B` first. Of the four among the first 60 seeds, three build both `B ∪ T` and
`B ∩ T`.

Not traced. What the four share: `T` is two wedges on the line, over different heights,
and `B` is the block and a wedge.

## Done when

The six ops of the scene build, or refuse for a reason that the scene has, in either
order; and the family is counted again.
