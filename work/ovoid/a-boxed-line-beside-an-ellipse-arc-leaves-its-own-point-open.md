---
id: a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open
kind: issue
title: A boxed line's pair with an ellipse arc leaves a reading open at every width of box
status: closed
opened: 2026-12-26
priority: P1
cost: H
branch: ovoid/plane-instance
closed: 2026-12-27
pr: 11916
---

Found when an ellipse arc's pair was put behind the profile's one question a pair
(`crates/profile/src/validate.rs`, `judge_pair`, `Gate::SegmentsMeet`).

Half of the 2:1 ellipse, and the line from `(x, 0.5)` to `(x, 3)`, read at ε 1e-9
with `x` in a box about 3, a metre clear of the arc, and about 0.5, where the line
crosses it:

At `Interval`:

| the box's half width | `x` = 3 | `x` = 0.5 |
|---|---|---|
| 0, 1e-12 | clear, nothing open | a crossing |
| 1e-8, 1e-6, 1e-3, 0.1 | clear, `SpanRead::On` open | undecided |

What is open is a distance from 0 to the box's whole width (0.002 at 1e-3), at every
width from 1e-8 up, so splitting the box does not close it short of about ε. Every
member answers with nothing open.

**What it costs.** No answer of this pair is wrong. A reader at plain `Interval` cannot
certify the box. **The drive could already**: it reads a leaf at `Sym<Interval>`, where an
end's distance from itself is one expression less itself, and there the review of PR 11769
read the pair clear with nothing open at 1e-6, 1e-3 and 0.1 before the change. A line that crosses in
every member is refused as undecided and not as a crossing.

**At `x` = 3, the point is the line's own end, read against the line.** `closed` offers
each span's ends as candidates, and `Found::read` (`crates/geom-brep/src/curve_pair.rs`)
reads a candidate on both spans, its own included. Over a box the end is as far from
itself as the box is wide, so `Span::read` leaves whether it is on its own carrier open.
An end is itself, and nobody reads it against its own span: the candidate has to carry
its end from `pose::end_candidates`.

**Tried in a scratch worktree** (PR 10614 with PR 10651's 929b0f5a22), with the end so
named: nothing is left open at `x` = 3 at any width in the table. `geom-brep` and
`profile` pass their `ci` suites but for one row, and PR 10614's own red one.

- **An end still asks whether it is at its span's other end**, for an arc that all but
  closes. It has to be asked as `Span::read` asks it: the start is itself with no
  reading; the stop is the start where the chord between them reads zero, and is itself
  otherwise, with a chord in the band left on the record. Asked of both ends, or with
  the band's chord refused, seven rows of `geom-brep` go red.
- **The one row left red expects a refusal that nothing needs any more**:
  `end_rule_rows::a_gap_is_read_over_a_box_and_an_open_one_joins_nothing`, at its last
  line. The box on the gap from 1.2 to 12 escalations refused by the end read against
  itself. It now answers one meeting in either order, as eight members across that box
  do, and still joins nothing. The line should say so.
- `a_closed_box_of_two_conics_answers_as_its_members` went red only under a cruder
  trial that told an end by its bounds, and passes with this one.

**At `x` = 0.5 it is the root**, which is another change and a row of its own:
[`a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes`](a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes.md).

`two-ends-that-are-one-vertex-are-read-against-each-other` is the same want of a name,
between two spans' ends.

**Done when** the pair clear of the arc leaves nothing open over each of those boxes. The
crossing was in this criterion, and moved to the row above. The row is
`crates/profile/src/validate.rs`, `an_ellipse_arcs_pair_leaves_one_answer`.

## Closed

PR 11769: a span's end is itself, and is read against no span of its own. The row above
asserts that the clear pair answers as its members do and leaves nothing open, at each of
the six half widths.
