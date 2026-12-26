---
id: a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes
kind: issue
title: A crossing of two curves in one plane is undecided over any box wider than about the tolerance
status: open
opened: 2026-12-26
priority: P1
cost: H
---

Split from
[`a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open`](a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open.md),
which names an end and leaves this.

**The input.** Half of the 2:1 ellipse, and the line from `(x, 0.5)` to `(x, 3)` with `x`
in a box about 0.5, at ε 1e-9. Every member crosses. The pair reads a crossing at a half
width of 0 and 1e-12, and undecided on `MeetRead::PairGap` at 1e-8, 1e-6, 1e-3 and 0.1.
The profile is refused either way, so no answer is wrong. But the refusal says that
nothing was decided, and a pair that may cross cannot be read over a box.

**The cause.** `Found::read_placed` (`crates/geom-brep/src/curve_pair.rs`) reads the gap
between the root's point on one curve and its point on the other. They are one point,
held as two boxes about it: 5e-8 apart at most for a half width of 1e-8, and 0.005 for
1e-3. Every in-plane arm hands its roots to that reading.

**What the gap backs.**

- **Over a box, nothing that an exact formula does not.** The first harmonics solve for
  the root in the scalar, so at `Interval` its parameters hold every member's root,
  rounding included. The certified subdivision, the arm of two ellipses, says the same of
  a root on a piece shown monotone (`crates/geom-brep/src/half_angle.rs`). On any other
  piece its contract has to be read first. The gap between two such boxes measures how
  wide they are and not how far the curves part.
- **At a point scalar, the arm's formula.** A parameter that is not the root's is refused,
  and never read as no meeting: `a_root_one_of_whose_places_is_wrong_is_refused` and
  `a_root_whose_places_part_is_refused` (`in_one_plane_rows.rs`). They hand
  `Found::read_placed` a root that no arm gave. Over 4,000 random pairs of each kind of
  curve that the arms take, at 1 cm, 1 m and 100 m, the largest gap at a root of the arm's
  own was 5.5 units in the last place of the size. None had a sine under 0.01.
- **The margin that a meeting reports** (`Hit::On`), which would need another meaning.

**What could replace it, charging nothing** (`[simple.conditioned]`, `docs/DESIGN.md`): the
root's place on each span as an expression of the inputs, with no root in it. Where a span
crosses the other curve once, its two ends lie on opposite sides of that curve, and each
side is a signed distance of a stored point from a stored curve. For the input above, the
line's ends lie inside and outside the ellipse, and the arc's ends lie right and left of
the line, at every member. That decides that the two spans cross with no gap, and the
root's parameters are then only where the meeting is reported. *Not worked out*:

- a span that crosses the other curve twice has both ends on one side. It has to be cut
  between the roots first, at a place that the arm decides, such as the harmonic's extreme;
- both curves' ends have to separate at one and the same root;
- the two rows above would then have to test the arm's formula itself.

**Beside it:** the box's root is as wide as the box over the sine of the angle, so its
place against a span's end, and its ring about a found corner, open sooner than a
member's. The second is
[`the-plane-reader-refuses-corners-and-pairs-that-seg-answers`](the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md).

**Done when** the pair above reads a crossing over the narrow boxes, each member's answer,
and the two rows named still refuse.
`crates/profile/src/validate.rs`, `an_ellipse_arcs_pair_leaves_one_answer`, says *Not yet*
of it.
