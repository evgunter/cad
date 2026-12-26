---
id: a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open
kind: issue
title: A boxed line's pair with an ellipse arc leaves a reading open at every width of box
status: open
opened: 2026-12-26
priority: P2
---

Found when an ellipse arc's pair was put behind the profile's one question a pair
(`crates/profile/src/validate.rs`, `judge_pair`, `Gate::SegmentsMeet`).

Half of the 2:1 ellipse, and the line from `(x, 0.5)` to `(x, 3)`, read at ε 1e-9
with `x` in a box about 3, a metre clear of the arc, and about 0.5, where the line
crosses it:

| the box's half width | `x` = 3 | `x` = 0.5 |
|---|---|---|
| 0, 1e-12 | clear, nothing open | a crossing |
| 1e-8, 1e-6, 1e-3, 0.1 | clear, `SpanRead::On` open | undecided |

What is open is a distance from 0 to the box's whole width (0.002 at 1e-3), at every
width from 1e-8 up, so splitting the box does not close it short of about ε. Every
member answers with nothing open.

**What it costs.** No answer is wrong. But a sketch whose walls move cannot be
certified over a box where a reading is left open, so one with an ellipse arc is
refused where the same sketch with a circle's arc may not be. A line that crosses in
every member is refused as undecided and not as a crossing.

**Which point it is: the line's own end, read against the line.** `closed` offers each
span's ends as candidates, and `Found::read` (`crates/geom-brep/src/curve_pair.rs`)
reads a candidate on both spans, its own included. Over a box the end is as far from
itself as the box is wide, so `Span::read` leaves whether it is on its own carrier
open. Which end a candidate is, is known where it is made (`pose::end_candidates`).

Tried: `Span::contact` answering `Hit::End` for a point that is the span's own end,
told by its printed bounds, which is no way to tell it. Nothing is left open at `x` = 3
at any width in the table. The crossing at 0.5 stays undecided, so that is another
cause, not traced. Two rows of `geom-brep` go red with it and I have not looked why:
`end_rule_rows::a_gap_is_read_over_a_box_and_an_open_one_joins_nothing` and
`a_closed_box_of_two_conics_answers_as_its_members`.

`two-ends-that-are-one-vertex-are-read-against-each-other` is the same want of a name,
between two spans' ends.

**Done when** the pair above leaves nothing open over each of those boxes, and the
crossing is one over the narrow ones. The row is
`crates/profile/src/validate.rs`, `an_ellipse_arcs_pair_leaves_one_answer`, which
says *Not yet* of it.
