---
id: two-chords-along-a-held-ruling-are-still-drawn-between-their-ends
kind: issue
title: A section chord along a cone's ruling, and a plane's chord along another solid's straight edge on a wall, are drawn between their two ends though a line for them is held
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-section-edge-takes-the-line-its-planes-determine, blend-contact-carriers-re-derive-the-directions-their-plan-held]
---

Left by `a-section-edge-takes-the-line-its-planes-determine`, whose sweep
read each place that mints a straight edge between two computed points
where its faces determine the line. Read, not measured.

- **A cone's rulings.** A plane through a cone's apex cuts it in two
  rulings that the section table states (`SectionCase::Straight`), and
  `chord_join`'s `ruling_chord` leaves both to the chord
  (`geom_brep::ruling_segment` answers for a cylinder alone). Which of the
  two the chord runs along has to be picked, and near tangent their
  direction is as poor as a chord's, so the pick needs a condition of its
  own as two planes' does (`planes_line_sine`). `boolean::join`'s
  `rulings_are_straight` reads a chord that states a line as a tangent
  one, and has to tell them apart first.
- **A plane's chord along the other solid's straight edge.** In
  `boolean::join`'s `GermLane::PlaneWall` and `WallPlane`, a germ along a
  line edge of the wall's solid takes `JoinLane::Planar(None)`: the edge
  holds the line, and the plane's side draws a chord.

The blend's straight mints are
`blend-contact-carriers-re-derive-the-directions-their-plan-held`, on
BAND.
