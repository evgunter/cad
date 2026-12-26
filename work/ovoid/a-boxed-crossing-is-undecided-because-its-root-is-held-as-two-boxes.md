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

- **The arm's rounding, at a point scalar.** Over 4,000 random pairs each of a line and a
  circle, a line and an ellipse, two circles, an ellipse and a circle, and two ellipses,
  at sizes 1 cm, 1 m and 100 m, the largest gap at a root was 5.5 units in the last place
  of the size. That is 1.2e-13 at 100 m. *Not measured*: a root at a shallow angle. None
  of those had a sine under 0.01.
- **The arm itself.** A parameter that is not the root's is refused, and never read as no
  meeting: `a_root_one_of_whose_places_is_wrong_is_refused` and
  `a_root_whose_places_part_is_refused` (`in_one_plane_rows.rs`).
- **The margin that a meeting reports** (`Hit::On`).

**What could replace it over a box.** A root is a point of both curves, so what is left
to ask is its place on each span. Two things have to stand in for the gap:

1. **That each parameter's box holds the root of every member.** The first harmonics solve
   for it in the scalar, so an enclosure holds it where the arm decided that both roots
   are there. For the certified subdivision, the arm of two ellipses, whether what it
   hands out is an enclosure or a witness inside one has to be read first.
2. **That no member refuses what the box answers.** A member still reads its rounding as
   a gap. So the box has to charge it: a bound of a few units in the last place of the
   two curves' sizes, decided against the zero. The bound has to be proved for each arm,
   and not taken from the measurement above.

**Beside it:** the box's root is as wide as the box over the sine of the angle, so its
place against a span's end, and its ring about a found corner, open sooner than a
member's. The second is
[`the-plane-reader-refuses-corners-and-pairs-that-seg-answers`](the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md).

**Done when** the pair above reads a crossing over the narrow boxes, each member's answer,
and the two rows named still refuse.
`crates/profile/src/validate.rs`, `an_ellipse_arcs_pair_leaves_one_answer`, says *Not yet*
of it.
