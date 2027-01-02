---
id: a-corner-crossing-a-side-faces-plane-away-from-the-face-refuses-the-leaf-that-holds-the-crossing
kind: issue
title: A corner that crosses the plane of the other body's side face, away from that face, refuses every leaf that holds the crossing
status: open
opened: 2026-12-24
priority: P2
---

Measured behind PR 10725, with that PR's change laid on
`attempts/pair-walk` (PR 10503), at ε 1e-9.

**Pose.** The unit block, and a prism over the triangle
`(2.5,0.5), (2.5,2), (1,2)` slid along `x` by `d`, both over `z` in `[0,1]`.
The two never touch: the block's nearest corner is 0.35 from the triangle's
long side. Their union certifies over each leaf on one side of `d = 0`,
`1e-3 ± 5e-4`, `4e-3 ± 2e-3`, `2e-3 ± 1.9e-3` and `-2e-3 ± 1.9e-3` among
them. A leaf that holds `d = 0` refuses, `1e-3 ± 5e-3` and `0 ± 0.02` alike:

    Escalated { decision: Coincidence(VertexOnFace), margin: [-0.004, 0.006],
                predicate: "topo::ReduceRead::VertexFaceSide" }

(on `main` the predicate is `topo::VertexFaceRead::Plane`, and a square
beside a triangle refuses the same way).

There the triangle's corner `(1+d, 2)` passes the plane `x = 1` of the
block's side, a unit away from that side. The reduction reads which side of
the *plane* the vertex is on before it asks whether the vertex is near the
*face*, so an answer that nothing rests on is undecided. Splitting narrows
the refusal to the leaves at `d = 0` and never clears it.

**Ordinary**, since any two corners that line up along an axis do it. How
often a drive meets it was not measured.

**Done** when `0 ± 0.02` certifies, or its refusal rests on a reading that
the result needs.

## Two more places (PR 10503, 2026-12-24)

**The tilted cut with a pocket**
(`crates/editor-core/tests/a_tilted_cut_with_a_pocket_parts_nowhere.rs`), read
door open, 64 leaves: 45 leaves certify, and two, each 2.4e-8 wide, stop at the
drive's depth on either side of lift −0.15, at `ReduceRead::VertexFaceSide` of
the second subtract. There the slanted wall's end `(0, 0.3 + 2/3·lift)` crosses
the plane of the pocket's roof, `y = 0.2`, which runs from `x = 0.4` to `0.6`
with the wall 0.14 over it. The sign does turn, so no smaller leaf decides it:
the drive can never certify a box that holds this lift, though the body is the
same on both sides.

**A solid's point** (`SolidPointRead::OnPlane`). The pose above as a subtract,
over `1e-3 ± 5e-3` in 16 leaves: 7 certified, one was left to the budget, and
the 8 past the crossing were refused as a turn, since there the sign is decided
and is the other one. With main `4ab56f77a9` merged those 8 certify: 15 do, and
the leaf that holds the crossing is left to the budget. Probably that is PR
10657, which reads only the faces near a point; it was not tried apart.

**A cure to weigh for the first**: ask whether the edge and the face are apart
(`crate::separating::apart`) before the sides of its ends, as the section pairs
do. It moves which decisions an `f64` build takes, and so its record; whether
it moves a body is to be shown.
- 2026-12-25 — **one more document, likely of this row** (BOXFINISH): the C `(0,0) (2,0) (2,1) (1,1) (1,1.5) (2+s,1.5) (2+s,2) (0,2)`
  extruded 1 m, its lower half cut off by a slab. Over `s = 0 ± 1e-3`, 10 of 12 leaves certify, and the two beside the place where the
  lips draw level run out of leaves. Over ±1e-6 the subtract builds and leaves four escalations of `VertexFaceRead::Plane`. That it is a
  lip's corner against the plane of the other lip's end is inferred from the pose.

## A plain sketch that may meet it (BOXFINISH, 2026-12-25)

A 5 x 5 plate with two square holes, `[1,2] x [1,2]` and
`[2+s,3+s] x [3,4]`, `s = 0 ± 1e-3`, extruded and cut across by a slab. Over
the whole box it leaves `topo::VertexFaceRead::Plane` open four times: the
side of the one hole at `x = 2` and the side of the other at `x = 2 + s` draw
level a metre apart. By the pose, and not traced to its asker. The same
document stops first at `profile::Gate::SegmentGap`, which is PR 11024's, so
it shows this one alone only past that.
