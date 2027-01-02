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

- **Two flat faces are done**: `gap` and `distance` read the second over
  itself, by its spread and its mean. Two axes, and a round face over a flat
  one, still lever the tilt at the sum of both faces' reach from where their
  carriers are stored (`arm`), and read the number there.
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
- *(Built for two flat faces.)* An offset's spread along the tilt, never
  normalized, from `b`'s cover. A radius about a point is the wrong shape: a 2 m × 20 mm
  beam rolled 1.75e-8 rad about its length moves 0.18ε at its edges, and a
  radius charges it 17.5ε.
- *(Built for a flat `b`.)* The mean, at `b`'s area centroid. An error in the centroid moves the number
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

**Not covered**: two large faces that touch over a small overlap, and lean
by more than ε over each whole face, are found as a contact that no form
says. Main has this too.
An edge over a face has it as well, by arithmetic and not run: a 1 m edge
that lies 1 mm over a face and leans by 2e-9 rad is found as lying on it at ε
1e-9, and its least offset is about −2ε.

**Rows it has to carry**: a turned and an extruded disc, alike in verdict,
number and rate; a chamfered corner; a turned 100 mm flange over a 1 mm
plate at 8 to 14ε per metre, which reads; two struts of one radius at 20°,
each cut back four radii from where their axes meet, whose `AxesMeet` rows
`min distance = 0` of the axes quiets (run on main at `6bb968ad790`: recorded, and refusing at
`Error`); and a triangular face at the edge of the spread.

PR 11261 has the formulas, over a ball about the mean of the faces'
corners, which its review refuted: the number's rate depended on where a
face's seam lies.
