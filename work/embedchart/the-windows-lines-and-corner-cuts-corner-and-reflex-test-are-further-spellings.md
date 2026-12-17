---
id: the-windows-lines-and-corner-cuts-corner-and-reflex-test-are-further-spellings
kind: issue
title: The whole-turn window's stored lines and corner_cut's chart corner and reflex test are further spellings of a coordinate line and a corner: fold them onto one corner helper
status: open
opened: 2026-12-05
priority: P3
cost: M
---


## Finding

From the reviews of `embedchart/grid-on-line` (PR 8309, 2026-12-05,
both reviewers). That unit added three readings that restate facts the
boundary already has a spelling for:

- **A coordinate line, a third time.** `cover::PeriodicChartWindow::step`
  records a step as a line held on a channel where its span box's two
  ends on that channel have one structure bracket (lo == hi), beside
  `clearance::iso_of` (variant and zero-coefficient reading, the one
  `Boundary` is built from) and `Lift`'s corner reading.
- **A chart corner, a third time.** `injective::corner_cut` reads a
  corner as a vertex with exactly two half-edges, coordinate lines on
  different axes, seams not counted, beside `corners` (the vertices two
  clips' edges share) and the convex corners `sides_are_the_faces`
  reads.
- **A reflex test, a second time.** `corner_cut`'s reflex test (an edge
  runs from the vertex away from the face's side of the other's line,
  by `forward` and `face_side`) beside `sides_are_the_faces`' `convex`.

Nothing is wrong today: each reading is sound on its own (the window's
lines only choose where a whole turn starts; any start holds the face).
But a fourth caller will pick one, and they can disagree on a harmonic
row whose box is wider than its value, or a corner a joint makes.

**Fold:** onto the corner helper on `Boundary` that
`embedchart/clip-end-k`'s designer proposes, with `iso_of` the one line
reading. The window's lines would come from the lift's rows read by
`iso_of` (it reads `Pcurve` and a `Lift`, which `cover` does not hold
today, so this is not a one-line change).

## 2026-12-05: from `embedchart/clip-end-k` (PR 8328)

K built no corner helper on `Boundary`. Its corner is the lift's own:
`clearance::image_ends` reads `Lift::joint_point` / `exit_point`, the meet
of two consecutive rows' coordinate lines in chain order, on one sheet
of the lift. The coordinate line now has one definition,
`geom_brep::Pcurve::coordinate_line`, which `iso_of` and `Lift` both
read. So the fold this row asks for is: either `corner_cut` (vertex key
to its two `Use::iso`) reads the lift's corners, or the image ends'
corners are carried onto `Boundary` per vertex, from the lift, so the
sheet stays the lift's, and `corner_cut` and `run_on` read them. The two
read the same values today (each line's held value is its `Iso::at`).
They decide "these two lines meet here" by different structure, a
vertex key against chain adjacency. A row where they disagree (a vertex
the loop passes twice, as at a seam) decides which. Not folded in PR 8328:
`corner_cut` reads only lines, so folding it changes no end K reads and
has nothing to pin.

## 2026-12-05: zero by structure, six spellings (review B of PR 8328)

The predicate "this coefficient is zero by structure" is spelled six
ways:

- `geom_brep::Pcurve::coordinate_line` (`pcurve_cache.rs`):
  `plain_constant() == Some(0.0)`, since PR 8328's fix pass;
- `geom_brep::Pcurve::stretched` (`pcurve_cache.rs`):
  `structure_bracket() == Some((0.0, 0.0))`;
- `topo::cover` (`cover.rs`, the closed run's straight test): the same
  `structure_bracket` reading;
- `topo::chart_region::exact_zero`: `lo == hi == 0` through `Bounds`;
- `topo::clearance::monotone_axes`: `injective::exactly(Interval::from_certified(x), 0.0)`;
- `topo::link` (`link.rs`, the parts sum): `plain_constant() == Some(0.0)`.

The `structure_bracket` ones read the value channel, so at `Dual` a
coefficient of value `0` carrying a parameter (derivative non-zero)
reads as zero though it moves with the parameter. Review B's probe
showed this for `coordinate_line` (now fixed, with a row); `stretched`
and `cover` predate it and are not fixed. The fold: one predicate, the
plain constant's, read by all six.

Review A of PR 8328 adds a seventh, decided rather than read:
`geom_brep::description::harmonic_row` decides each channel `Held`,
`Turns` or `Slides` against the band (its `zero` is a band margin), so a
channel that is not zero by structure can still read as held there. It
is the shared row's crossing reading, not the coordinate line's
definition, but it answers the same question with another rule. And the
"moves linearly" half of `coordinate_line` (an angle, or a free channel
with no `cos` or `sin` term) is spelled again in `clearance::monotone_axes`,
`chart_region::pcurve_entry`'s harmonic arm and `Pcurve::stretched`.

## Two more spellings (`embedchart/opposite-quadrant`, PR 8336)

`corner_cut`'s chart corner is now one function, `chart_corners`, which
`rect_corners` reads too. Two spellings remain of "a vertex's two lines
are the rectangle's sides": `zero_of`'s corner of two clips (both
clips hold the vertex) and `rect_corners` (its lines touch the sides,
no clip holds it). `zero_of` reads the second only where the first
names nothing, so they cannot disagree on a zero, but a fold onto the
corner helper would read one.
