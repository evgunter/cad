---
id: two-chords-along-a-held-ruling-are-still-drawn-between-their-ends
kind: issue
title: A section chord along a cone's ruling, and a chord along another solid's straight edge, do not take the line that is held for them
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
  `chord_join`'s `chord_spec` leaves both to the chord. They are at hand,
  but not free: which of the two the chord runs along is `edge_line`'s to
  pick, and unlike a cylinder's axis they turn as the plane nears tangent,
  so that pose wants a decision of its own, as two planes' sine has.
  `boolean::join`'s `rulings_are_straight` reads a chord that states a line
  as a tangent one, and has to tell them apart first.
- **A plane's chord along the other solid's straight edge.** In
  `boolean::join`'s `GermLane::PlaneWall` and `WallPlane`, a germ along a
  line edge of the wall's solid takes `JoinLane::AlongRuling`: the edge
  holds the line, and the plane's side draws a chord.
- **The same between two planes.** In `GermLane::Planar` a germ can run
  along a straight edge of one solid too (`along_edge_conic`), and the
  other solid's chord takes the line of the two faces' planes
  (`JoinLane::Planar`) and does not ask the edge for its own. Both lines
  hold the chord to the band, so this is the least of the three.

The blend's straight mints are
`blend-contact-carriers-re-derive-the-directions-their-plan-held`, on
BAND.
