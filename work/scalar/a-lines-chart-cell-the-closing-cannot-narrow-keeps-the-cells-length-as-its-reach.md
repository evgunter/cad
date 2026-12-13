---
id: a-lines-chart-cell-the-closing-cannot-narrow-keeps-the-cells-length-as-its-reach
kind: issue
title: A line's chart cell the closing cannot narrow keeps the cell's length as its reach, and no row crosses a line through a chart's trim edge
status: open
opened: 2026-12-04
priority: P1
---

Found by PR 8161's reviews.

`crates/geom-brep/src/curve_face/line_patch.rs:835` (`closed`): a found line × chart crossing is closed on by proved signs until the scalar no longer tells the region's ends apart along the line. Where no cut of the region reads one part holding the crossing and every other clear (`Closing::Unread`, line 867), or the depth cap is reached (`Closing::Depth`, `CLOSE_DEPTH` at line 177), the crossing keeps the region it stopped at: its `Advance` is that region's, the door admits any parameter inside it, and its reach is the region's length along the line, up to the walk's cell (micrometres on a metre chart).

What follows:

- A reader that decides for every candidate (`Place::decide_each`, `cross.rs:691`) reads such a crossing as a stretch and refuses (`Each::Stretch`); a crossing through it that lands on a trim edge refuses at the face reading. Sound, and a refusal where a closed crossing answers.
- `line_patch::Measure` records it since PR 8161 (`closing`, `unclosed`), and nothing reads those fields outside a measured reading.
- No row crosses a line through a spline chart's TRIM edge: the conic's trim-edge row is `topo::boolean::face_reading_rows::a_circles_bisected_crossing_on_the_trim_edge_reads_the_edge`, and the line × chart door has none.

What it needs: a fixture on which the closing stops short (a crossing where the proved signs fail on every cut: a shallow one near a patch seam is the place to look), a row pinning what the door and the face reading then answer, and a line × chart trim-edge row beside the circle's. If the un-narrowed case is common on real bodies, the closing wants another way to narrow (a cut along the line's advance where the chart's cuts all refuse).

## Measured 2026-12-13 (`scalar/a-line-cell-the-closing-cannot-narrow`, base 3220734c9)

A throwaway instrument (not committed) printed every closing's stop and
the width of the advance it kept, over the default-eps fast set of
`geom-brep`, `topo`, `sweep` and `step-import` (11 427 tests): **95
closings, 38 `Spread`, 57 `Unread`, 0 `Depth`; the widest advance any
of them kept is 2.9·10⁻¹³** (an interval row), every `f64` one at most
2·10⁻¹⁵. `Unread` at `f64` is the closing stopping a few ulps wide, where
a cut's parts no longer read past rounding: closed in all but name. A
probe of 60 random rational patches with rays at and beside the knot
line, tilts down to 10⁻⁴, at `f64` and at intervals, kept at most
4·10⁻¹⁰ (an interval at tilt 10⁻⁴, about the enclosure's own spread).
The slow set, python and the demos were not instrumented.

**Where it stops short**: a chart whose parameters do not resolve the
crossing. On knots at `10¹⁰` the narrowing cuts the region past where a
part's rectangle has area, and the closing refuses every such part
(`Walk::closed`, "a part with no area"), so the crossing keeps the
region the narrowing left: 1.3·10⁻⁶ on the saddle at band (1e-9, 1e-6),
6·10⁻⁸ on the spline wall at the witness band. The storing door refuses
its middle (`StoreRefusal::Unadmitted`, `Off` at ε 1e-9 and 1e-12, in
the gap at 1e-6) and the face reading hands that back
(`FaceCrossings::Unstored`). Nothing reaches the cell's length: the
narrowing has already cut the region to within a few times the band's escalation
before the closing starts.

Not built: the closing's other way to narrow (a cut of a one-cell part
on its own net, below the chart's parameter resolution, or along the
line's advance). No body reaches a wide stop, so the reach stays sound
and as wide as the narrowing left it. Rows:
`line_patch::rows::a_crossing_the_charts_parameters_do_not_resolve_keeps_its_region`,
`topo::boolean::face_reading_rows::a_lines_crossing_a_spline_charts_parameters_do_not_resolve_is_unstored`,
and the trim-edge row
`topo::boolean::face_reading_rows::a_lines_closed_crossing_on_a_spline_charts_trim_edge_reads_the_edge`.
