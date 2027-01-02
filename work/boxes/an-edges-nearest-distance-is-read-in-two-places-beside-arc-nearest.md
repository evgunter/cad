---
id: an-edges-nearest-distance-is-read-in-two-places-beside-arc-nearest
kind: issue
title: How near an edge comes to a point is read by solid_contain::edge_clearance and link::clearance, each by its own rule per kind, beside cover::arc_nearest
status: open
opened: 2026-12-27
priority: P3
cost: M
---


Found on 2026-12-27 by reading every site that the gate `cover-kind-match.sh`
counted, when the gate was deleted. Read, and nothing run.

`cover::arc_nearest` (`crates/topo/src/cover.rs:2863`) is the one home of how near
an arc comes to a point, from below: `geom::Curve3::distance_within` on a line
and a circle, and the cover's nearest on any other kind. Two functions answer
the same question of a body's edge by a rule of their own
(DESIGN `[one-way.places]`):

- **`solid_contain::edge_clearance`** (`crates/topo/src/solid_contain.rs:4325`,
  read at `:4126` and at `crates/topo/src/side_reader.rs:564`): a line edge as the
  segment between its vertices, a circle by `distance_within`, and `None` for
  any other kind. Given a face's normal, it reads a line edge across it, which
  keeps a shared part along the normal out of an enclosure over a box.
  `arc_nearest` has no such reading.
- **`link::clearance`** (`crates/topo/src/link.rs:4101`, read at `:3318`
  and at `crates/topo/src/census.rs:15599` and `:15667`): a line edge as the segment
  between its vertices, and any curved edge by its **whole carrier**
  (`Curve3::clearance`), so a short arc is read as near as its full circle is.
  A spline is refused as `CurvedUnread::Unreadable`, where its cover has a
  nearest distance.

**The fix**: both read `arc_nearest`, or an edge's form of it beside
`edge_cover`, with the reading across a normal kept as that form's option. A
curved edge's clearance then grows to its arc's, and a spline's is read. Both
move margins, so the change says which verdicts moved.

The sweep blend's own near and far of an arc is
`work/band/an-arcs-near-extent-is-spelled-beside-the-circles-clearance.md`.
