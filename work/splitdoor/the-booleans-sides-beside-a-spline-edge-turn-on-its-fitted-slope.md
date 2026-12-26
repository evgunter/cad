---
id: the-booleans-sides-beside-a-spline-edge-turn-on-its-fitted-slope
kind: issue
title: The boolean and the splitter read which side of a spline edge a face or a ring lies on from the edge's fitted slope, which its certificate does not bound
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by reading, 2026-12-26 (CENSUSREAD, `runs-cover-way`). **No body has been
built that shows it.**

A spline edge's certificate bounds where the fitted curve runs, within ε, and
says nothing of its slope. A bend back over less than ε is certified, inside the
edge as at its ends, and the slope there may point any way.

[The corner's sectors](a-boolean-or-split-corner-turns-on-a-splines-fitted-slope.md)
are read by such a slope at a vertex. These read one along an edge, or beside
where a chord leaves, and each turns a face's normal by it to say which side
the face or the ring lies on:

- `boolean/reduce.rs` `sheets_part`: whether two touching sheets part, by the
  slope of the crossing edge and of the boundary edge that it lands on;
- `boolean/join.rs` `seam_germ_side`: the side of a region that a section
  chord bounds, by the chord's slope at its middle;
- `boolean/slit.rs` `walls_inside`: the sides of the two walls beside an edge
  that lies in a face, by its slope at its middle;
- `boolean/zip.rs`, the closed seam's sense: which way the outer half and the
  ring's leave their one vertex;
- `chord_join.rs` `edge_is_paired_section`: whether a chord leaves as the edge
  beside it does, by the edge's slope where it starts;
- `chord_join.rs` `IslandReading`'s arrival (`along`, `arriving`): the left of the
  loop where the path arrives, by the edge's slope there.

**Not looked at: which of these a spline edge reaches.** Some refuse a spline
face or carrier first. That is the first step. The boolean's result is
validated afterwards, which stops an invalid body and **not a valid wrong one**.

## What a fix takes

At a place on two faces that cross, the direction from the two faces, as
`census::ground::along_faces` reads it; for a question of which way one curve
runs along another, the order of two places, as `runs_ahead` in
`census/curved.rs` reads it. A conic, an ellipse, a spiric and a line keep their
own slopes.

A row for each reader that a spline reaches: an edge bent back by less than ε
where the reader takes its slope.
