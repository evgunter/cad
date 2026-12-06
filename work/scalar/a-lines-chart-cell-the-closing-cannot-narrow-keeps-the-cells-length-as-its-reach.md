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
