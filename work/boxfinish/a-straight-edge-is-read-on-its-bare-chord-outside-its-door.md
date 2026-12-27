---
id: a-straight-edge-is-read-on-its-bare-chord-outside-its-door
kind: issue
title: Readers outside the straight edge's door draw an edge's bare chord or read its stored line, so one edge is read two ways and, over a box, wide where its planes say which way it runs
status: closed
opened: 2026-12-23
closed: 2026-12-25
priority: P2
cost: M
pr: 11076
---

Left by PR 10137, whose door (`topo::straight_edge`) reads a straight edge on
the chord of its vertices and narrows its direction by its two planes'. The
census, the point-in-loop walk's boundary pass and the overlap's witness search
read through it. These do not.

**They draw the bare chord:**

- `star/departure.rs`, `Departure::of`: how every straight edge leaves a
  vertex. It feeds the star's walk, `fate`, `validate` and the sector readers.
  On a brick whose far side is a box, an edge whose course stands still leaves
  its corner 1.3e-4 wide (`review/readers-2`, `b5`).
- `census.rs`, `span_clear_as`: a face's sides, read against a stretch on the
  course, so that the census reads one edge both ways.
- `boolean/reduce.rs`, `held_at_corners`: a line edge of a face from its corner.
- `containment.rs`, `polygon_walk` and `ray_walk::ray_crossings`: the ray's
  count over a loop's straight edges.
- `validate.rs`, check 9's arm 5: `MeetSegment::Line` holds two points, and
  `segments_meet` (a line against an arc) and `window` (a point's place on the
  line) draw the unit between them.
- `ruled_region.rs`, `on_edge`: a ruled face's straight edge, between its stored
  line's points at the two ends of its interval.
- `link.rs`, a cone's touch along an edge: which side of the apex the edge's
  ends stand on.
- `census.rs`, `meetings`: a loop's straight edge that has no certified curve,
  between its two loop ends. It has no description to give it two planes.

**They read the stored line:**

- `boolean/face_reading.rs`, the place beside a boundary edge that was left
  undecided: it reads that edge on `member.curve`, and keeps no parameter of
  it.
- `face_boundary.rs`, `FaceBoundary::stored_spans`: the boolean's crossing pass
  (`carrier_cross.rs`, `read_boundary`), which keeps the parameter that it finds
  and splits the edge there.
- `census.rs`, `line_passes`: the ray's pass over a body's edges, which asks how
  far a line stands from the edge's and never meets its vertices.

There are about 200 more places in `topo` and `sweep` that match on a line
carrier. Nobody has sorted them.

**Two parameter frames for one edge.** A course's parameter runs from the edge's
first vertex, and the stored line's from any point of it. Both are a
`(Curve3, (T, T))`, and only a method's name tells them apart
(`FaceBoundary::stored_spans` against `courses`, `carrier_read` against
`EdgeCurve::params`). The review found two places that handed one to the other,
both cured there.

**What it costs.** Over a box a chord's direction is as wide as the box over the
edge's length, so these leave undecided what the door decides. At `f64` the
door's line is the chord, drawn from the edge's first vertex, so it differs from
the bare one by rounding at most, where a reader draws that in its loop's order.
No document has been seen to lose a leaf to it.

**What moving one risks.** The door's reading is the chord's own expression with
a value no wider, so what the bare chord certifies should stay certified. That is
measured on the readers that PR 10137 moved (none of main's certificates lost
on 1,600 generated models, 400 random pairs of blocks and 160 random booleans),
and not on these.

**What done is.** Each takes the edge's course, the ones that keep a parameter
hand it on in the frame that the operation splits in, and a type tells the two
frames apart.

## Closed (2026-12-25)

By class, on main `df5b6d1b478`:

- **A unit direction drawn off two vertices: on the course now**
  (`topo::straight_edge::heading`, which says how an edge leaves the start of a
  half-edge). `Departure::of`; the Boolean's bound of it, `link::Dir::of_bound`,
  which drew the chord a second time; `held_at_corners`; check 9's lines
  (`lines_meet`, `segments_meet`, `window`).
- **No direction taken, so nothing to narrow**: `polygon_walk` and
  `ray_walk::ray_crossings` read the points' own coordinates.
- **No edge with two planes**: `meetings`' loop edge with no certified curve;
  `ruled_region`'s `on_edge`, between two points of the stored line; the cone's
  touch in `link.rs`, which asks lengths and sides.
- **The stored line**: `stored_spans`, `line_passes` and `boolean/face_reading.rs`
  stay on it, each for a reason:
  `three-readers-take-a-straight-edges-stored-line-beside-its-course`.
  This row was wrong of `face_reading`: it hands the edge's parameter on, and the
  body stores what is solved from it.
- `span_clear_as` is no longer in the tree.

**The two frames are told apart by type.** `carrier_read` hands a `CarrierRead`,
and `stored_parameter` is the one way back to the stored curve.

**What it was worth.** Over a box a bare chord leaves a reading open and never
answers one wrongly. Of 1,600 random splits and booleans of prisms one more
certifies and none is lost, and 940 pairs of rectangles are as before.
