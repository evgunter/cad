---
id: a-lines-chart-cell-the-closing-cannot-narrow-keeps-the-cells-length-as-its-reach
kind: issue
title: A line's chart cell the closing cannot narrow keeps the cell's length as its reach, and no row crosses a line through a chart's trim edge
status: open
opened: 2026-12-04
priority: P2
---

Found by PR 8161's reviews.

`crates/geom-brep/src/curve_face/line_patch.rs:835` (`closed`): a found line × chart crossing is closed on by proved signs until the scalar no longer tells the region's ends apart along the line. Where no cut of the region reads one part holding the crossing and every other clear (`Closing::Unread`, line 867), or the depth cap is reached (`Closing::Depth`, `CLOSE_DEPTH` at line 177), the crossing keeps the region it stopped at: its `Advance` is that region's, the door admits any parameter inside it, and its reach is the region's length along the line, up to the walk's cell (micrometres on a metre chart).

What follows:

- A reader that decides for every candidate (`Place::decide_each`, `cross.rs:691`) reads such a crossing as a stretch and refuses (`Each::Stretch`); a crossing through it that lands on a trim edge refuses at the face reading. Sound, and a refusal where a closed crossing answers.
- `line_patch::Measure` records it since PR 8161 (`closing`, `unclosed`), and nothing reads those fields outside a measured reading.
- No row crosses a line through a spline chart's TRIM edge: the conic's trim-edge row is `topo::boolean::face_reading_rows::a_circles_bisected_crossing_on_the_trim_edge_reads_the_edge`, and the line × chart door has none.

What it needs: a fixture on which the closing stops short (a crossing where the proved signs fail on every cut: a shallow one near a patch seam is the place to look), a row pinning what the door and the face reading then answer, and a line × chart trim-edge row beside the circle's. If the un-narrowed case is common on real bodies, the closing wants another way to narrow (a cut along the line's advance where the chart's cuts all refuse).

## Measured 2026-12-13 (`scalar/a-line-cell-the-closing-cannot-narrow`, PR 9145, and its review)

**Bodies.** A throwaway instrument (not committed) printed every
closing's stop and the width of the advance it kept, over the
default-eps fast set of `geom-brep`, `topo`, `sweep` and `step-import`
(11 427 tests): 95 closings, 38 `Spread`, 57 `Unread`, 0 `Depth`; the
widest advance kept is 2.9·10⁻¹³ (an interval row), every `f64` one at
most 2·10⁻¹⁵. The population is unit-knot kernel lofts and sweeps: the
review counted 33 172 of 33 172 charts on knots near `[0, 1]`, and 97 of
99 in the fast set. `step-import` logged zero closings, so imported
charts are unmeasured, and by the table below they are the population
that matters. The slow set, python and the demos were not instrumented.

**Knot magnitude is what widens it.** On knots near `[0, 1]`, an
`Unread` at `f64` stops a few ulps wide (random unit-knot patches of
degree 2, 3 and 5, tilts down to 10⁻⁴: at most 3.3·10⁻¹⁴). Off them it
does not. The review's measure of the kept width on the spline wall
(`face_reading_rows.rs` `spline_wall_face`), the line through its rim,
the witness band:

| knots at | kept width |
|---|---|
| 0 | 2.2·10⁻¹⁶ |
| 10³ | 3.8·10⁻¹³ (~1700 scalars) |
| 10⁶ | 3.6·10⁻¹⁰ |
| 10¹⁰ | 6.0·10⁻⁸ (up to 6.5·10⁻⁷) |

The mechanism: the narrowing cuts the region past where a part's
rectangle has area, and `Walk::closed` refuses every such part ("a part
with no area"), so the crossing keeps what the narrowing left. That is
bounded by the chart's parameter resolution over the line's tilt, not
by the band: a saddle on knots at 10¹⁰, tilt 10⁻⁴, band (1e-12, 1e-9)
kept 1.2·10⁻⁴, and on knots at 10¹³, band (1e-9, 1e-6), 1.3·10⁻³. The
brackets stay sound: no bracket was found that misses its root.

**The door refuses on far knots for a reason of its own.** On knots at
10¹⁰ the storing door answers `StoreRefusal::Unadmitted` (`Off`,
`spline_face_stored_root_on`, at ε 1e-9 and 1e-12; in the gap at 1e-6)
and the face reading hands it back (`FaceCrossings::Unstored`). Not
for the bracket's width: with the "no area" guard dropped, the closing
runs to `Closing::Spread` (depth 102), every bracket is 0 to 2 scalars
on the root, and the door still answers `Off` on all 16 crossings of 12
lines. The refusal is the door's foot check at that knot magnitude
(`certify.rs` `admit_stored`, the `Door::SplineFace` arm), likely its
foot's parameters, `2·10⁻⁶` apart there. At ε 1e-12, knots at 10⁶ are
already `Unstored` on 16 of 16 crossings (15 `Off`, 1 `Undecided`); at
ε 1e-9 they store and read `OnEdge`.

**Follow-up, scoped to two things**: the closing's narrowing below the
chart's parameter resolution (a cut of a one-cell part on its own net,
or along the line's advance), and the door's foot check at large knot
magnitude. The first alone does not lift the refusal.

Rows:
`line_patch::rows::a_crossing_the_charts_parameters_do_not_resolve_keeps_its_region`,
`topo::boolean::face_reading_rows::a_lines_crossing_of_a_spline_chart_on_far_knots_is_unstored`,
and the trim-edge row
`topo::boolean::face_reading_rows::a_lines_closed_crossing_on_a_spline_charts_trim_edge_reads_the_edge`
(on a recharted face production cannot make: its trim reads only on its
boundary).

## Re-prioritised at PR 9145's merge (2026-12-13): P1 to P2

This is the orchestrator's call. The row was P1 because a wide `Advance` could be admitted with the cell's length as its reach, so a reader might decide on a bracket it did not hold. PR 9145's rows and its review measured that and found every kept bracket sound. No bracket missed its root over the instrumented fast set at two ε, nor on the review's probes on knots up to 10¹³. What is left is a refusal (`Unstored`, a typed `CrossingNotStored` in the sweep) at large knot magnitude, not a wrong answer: a capability gap.

The first step when this row is taken up: measure imported charts (STEP files whose knot vectors run far from `[0, 1]`). If everyday imports reach the refusal, it goes back to P1.
