---
id: a-measure-is-read-where-its-faces-carriers-are-stored
kind: issue
title: A distance is read where its faces' carriers are stored, and two axes that meet kilometres off their pins are 0 apart
status: dispatched
opened: 2026-12-25
priority: P1
cost: H
branch: lever/lengths
---

**The rule** is ERROR-DESIGN E3: an `offset(b, from a)` is the set of
heights of `b`'s points off `a` carried on, and a `distance(a, b)` the set of
distances between the two parts as they end. `min` and `max` name the ends of
the set, and the bare word is for one number, to within ε. This row is what
the code does instead.

**What happens today** (`crates/editor-core/src/eval/measure.rs`), at ε 1e-9:

- `parallel` levers the tilt at the sum of both faces' reach from where
  their carriers are stored, and the number is read at those points. A
  10 mm cap resting over a 3-4-5 wall, 4.1e-8 rad off, refuses wherever it
  is drawn. A cap drawn 1 m from its sketch's origin is priced over 2 m.
- `pose_distance` answers two axes that are not parallel with the length
  of their common perpendicular. Two pins of radius 2 mm and 1 cm long
  that stand 10 mm apart, one leaning toward the other by 1e-6 rad, read
  0, since the lines meet 10 km off. An assertion of at most 1 mm holds,
  and one of at least 9 mm is violated.

- `gap` answers for every point between two flat faces, and for the lowest
  end of an edge over a face (`face_reads_edge`), while the same edge over a
  plane pose has to be parallel to it (`line_off_plane`).

**To build.**

- `offset`, `min offset`, `max offset` and `distance` as the length
  primitives, and `min distance` between parts as the requirement that
  `clearance` is now, in the document, the viewer's tools and Python, in
  place of `gap`, `distance` and `clearance`. `distance` of two cylinder
  faces, which reads their axes, goes, and the author writes the axes.
- `project(x, onto axis)`, `x` a face, several faces or a part. An axis is
  the endless line everywhere, and an offset of one that is not projected is
  rejected where it is written, with the projected form offered. Each
  connected piece of `x` gives one stretch, and the gaps between them stay
  gaps. Its ends are `x`'s extreme points along the line: exact on straight
  and circular edges, and bounds on splines, which serve a bare `offset` and
  not a `min` that is reached at an end. It reads built geometry, so only a
  measure takes it. The viewer writes it from two picks.
- A finding that says two axes are one mints the projected form, and accepts
  it in either order. The kernel decides such a row over the parts, and a lean
  that is within ε there can be past it further out.
- Where `min distance` of two axes is reached off both parts, the report says
  how far off.
- `b` as several faces, with a pick that takes a round wall whole: a circle's
  wall is built as two halves, and a pin 1 mm off centre in its bore reads
  1 mm on the near half and 1.94 mm on the far one.
- `min` and `max` of a round face as it ends: the tangent line is decided to
  lie in the face, else the extreme is on its boundary. Until that is built,
  a face not decided to hold its tangent line refuses. Today's round `gap`
  reads the whole carrier. In three of the six nestings of two round faces
  today's number is the `max` (two bores side by side, a pin or a bore nested
  in one like it).
- An offset's spread along the tilt `n_b − (n_a·n_b)·n_a`, never normalized,
  from `b`'s cover. A radius about a point is the wrong shape: a 2 m × 20 mm
  beam rolled 1.75e-8 rad about its length moves 0.18ε at its edges, and a
  radius charges it 17.5ε.
- The mean, at `b`'s area centroid. An error in the centroid moves the number
  by at most the tilt times that error, so where there is no closed form a
  sum serves. At a dual scalar the rate is the mean's.
- `min distance` of two axes, with its place. Its lever is the session box,
  and nearly parallel axes are badly conditioned: measure how far rounding
  moves the number just past the limit. It has to read wherever
  the kernel records `AxesMeet`, which decides "not parallel" over the
  operation's region, and may ask nothing about where the lines pass closest.
  The two have to share that reading, or this one be no stricter.
  `axes_parallel` and the `coaxial` flag in `checks/at_rest.rs` go, since they
  tell apart the two things that one `distance` means today.
- Both rates of a `min` or a `max` where several points are the extreme
  (`work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`), and no
  `rss` over a parameter whose two rates differ.
- The finding mints the form that says its row, in the order that reads.
  **Go through every contact row first** and show which form says
  it, and by which end: an edge or a vertex against a round face, an edge or a vertex. No
  designer went through those rows.
- Where someone writes `min distance = 0` over a found contact, the assertion
  tool offers the form that the finding would mint
  (`work/clear/a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways.md`).
- The mark on a stackup's row says that the parameter leans the parts, and
  at what lean the measure ends.

- An offset from an edge or a vertex is rejected where it is written, with what
  can be written in its place: the `min distance` of the two, `from axis of` the
  edge for its endless line, or the face whose side is meant. The kind is known
  there, so no geometry is read.
- `min distance` of two edges, of an edge and a vertex, and `distance` of two
  vertices: a value where E3 says so, and a clearance's seats take an edge and a
  vertex elsewhere (`SlotKind::Cleared` takes a body or a face today). `= 0` holds by
  one pair of points within ε, which the census has found, so it may not wait
  for a certified sweep: a claim that refuses quiets nothing, and every clearance
  refuses at `f64` today (`NeedsCertifyingLane`, asked in `eval/wire.rs` before any
  bound is read; held by `two_picks_of_one_copy_are_two_bodies`). These forms then
  say the `Meet` of two edges that run on into the material too, which no form
  says today.
- `link_reads` goes, and with it the only callers of `Link::lowest_on`
  outside tests (`work/pointlink/a-links-least-is-asked-of-an-edge-alone.md`).
- The viewer, from two picks: a face is what is measured from, whichever was
  picked first. Two edges, or an edge and a vertex, offer `min distance`, and a
  straight edge offers "from the edge's endless line" beside it, each with its
  number.

**Not covered**: two large faces that touch over a small overlap, and lean
by more than ε over each whole face, are found as a contact that no form
says. A long edge that leans over a small face is the same: 1 m long, 1 mm of it
over the face and 2e-9 rad off, its `min offset` is about −2ε at ε 1e-9 (by
arithmetic). Main has both. An edge or a vertex that touches a cone, a torus or a
spline has no form either, since E3 carries on no such face.

**Rows it has to carry**: a turned and an extruded disc, alike in verdict,
number and rate; a chamfered corner; a turned 100 mm flange over a 1 mm
plate at 8 to 14ε per metre, which reads; two struts of one radius at 20°,
each cut back four radii from where their axes meet, whose `AxesMeet` rows
`min distance = 0` of the axes quiets (run on main at `6bb968ad790`: recorded, and refusing at
`Error`); and a triangular face at the edge of the spread.

PR 11261 has the formulas, over a ball about the mean of the faces'
corners, which its review refuted: the number's rate depended on where a
face's seam lies.
