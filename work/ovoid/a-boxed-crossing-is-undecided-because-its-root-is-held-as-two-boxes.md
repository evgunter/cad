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
in a box about 0.5, at ε 1e-9. Every member crosses. At `Interval` the pair reads a crossing
at a half width of 0 and 1e-12, and undecided on `MeetRead::PairGap` at 1e-8, 1e-6, 1e-3 and
0.1. At `Sym<Interval>`, the drive's scalar, the review of PR 11769 read a crossing at 1e-6,
and undecided at 1e-3 and 0.1.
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
  own was 5.5 units in the last place of the size. That was a scratch run, and no row holds
  it. None had a sine under 0.01, where the gap is largest.
- **The margin that a meeting reports** (`Hit::On`), which would need another meaning.

**What could replace it, charging nothing** (`[simple.conditioned]`, `docs/DESIGN.md`): the
root's place on each span as an expression of the inputs, with no root in it. That is a
direction and not a method yet.

**The sides of the ends are not enough.** For the input above the line's ends lie inside and
outside the ellipse, and the arc's right and left of the line, at every member. That shows
that each span crosses the other's *carrier*. It does not show that the spans meet: with the
lower half of the same ellipse all four sides are the same, and the line leaves the ellipse at
y = 0.968 where the arc crosses the line at y = −0.968. **That the two spans cross at one and
the same root is what the gap reads today**, and it is the whole of what a replacement has to
show. Also not worked out:

- a span that crosses the other curve twice, or a pair of ellipses with up to four roots, has
  to be cut between its roots first, and only a first harmonic gives a place to cut at;
- a touch changes no side, and near one the cut's own place is read in the band;
- an end within the band of the other curve has no decided side. The ends are read first, so
  the order of the two readings has to be said;
- the root's boxes are still read after this: meetings are ordered by parameter, a ring is
  measured from the meeting's point, and a meeting reports the gap as its margin.

**Beside it:** the box's root is as wide as the box over the sine of the angle, so its
place against a span's end, and its ring about a found corner, open sooner than a
member's. The second is
[`the-plane-reader-refuses-corners-and-pairs-that-seg-answers`](the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md).

**Done when** the pair above reads a crossing at `Interval` over the narrow boxes, each
member's answer; the same line with the lower half of the ellipse reads none; and a parameter
that is not the root's is still refused at a point scalar, by the two rows named or by rows
that ask it of the arm. `crates/profile/src/validate.rs`,
`an_ellipse_arcs_pair_leaves_one_answer`, says *Not yet* of it.
