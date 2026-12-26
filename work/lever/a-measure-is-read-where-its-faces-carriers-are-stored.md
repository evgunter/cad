---
id: a-measure-is-read-where-its-faces-carriers-are-stored
kind: issue
title: A distance is read where its faces' carriers are stored, and two axes that meet kilometres off their pins are 0 apart
status: open
opened: 2026-12-25
priority: P1
cost: H
---

**The rule** is ERROR-DESIGN E3: `offset(b, from a)` is one number that is
true, to within ε, of every point of `b`, or it refuses; `least offset(b,
from a)` is its closest point's; and `clearance(a, b)` bounds how close the
two parts come. This row is what the code does instead.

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

- `offset` and `least offset` as the two length primitives, in the document,
  the viewer's measure tool and Python, in place of `gap` and `distance`.
  `distance` of two cylinder faces, which reads their axes, goes, and the
  author writes the axes.
- An offset's spread along the tilt `n_b − (n_a·n_b)·n_a`, never normalized,
  from `b`'s cover. A radius about a point is the wrong shape: a 2 m × 20 mm
  beam rolled 1.75e-8 rad about its length moves 0.18ε at its edges, and a
  radius charges it 17.5ε.
- The mean, at `b`'s area centroid. An error in the centroid moves the number
  by at most the tilt times that error, so where there is no closed form a
  sum serves. At a dual scalar the rate is the mean's.
- `least offset` for an edge, a vertex and two axes, with its place. Between
  axes it has to read wherever the kernel records `AxesMeet`, which decides
  "not parallel" over the operation's region, and may ask nothing about where
  the lines pass closest. The two have to share that reading, or this one be
  no stricter. `axes_parallel` and the `coaxial` flag in `checks/at_rest.rs`
  go, since they tell apart the two things that one `distance` means today.
- The finding mints the form that says its row, in the order that reads.
  **Go through every contact row first** and show which of the two forms
  says it: an edge or a vertex against a round face, an edge or a vertex. No
  designer went through those rows.
- Where someone writes `clearance = 0` over a found contact, the assertion
  tool offers the form that the finding would mint
  (`work/clear/a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways.md`).
- The mark on a stackup's row says that the parameter leans the parts, and
  at what lean the measure ends.

**Not covered**: two large faces that touch over a small overlap, and lean
by more than ε over each whole face, are found as a contact that no form
says. Main has this too.

**Rows it has to carry**: a turned and an extruded disc, alike in verdict,
number and rate; a chamfered corner; a turned 100 mm flange over a 1 mm
plate at 8 to 14ε per metre, which reads; two struts of one radius at 20°,
each cut back four radii from where their axes meet, whose `AxesMeet` rows
`least offset = 0` quiets (run on main at `6bb968ad790`: recorded, and refusing at
`Error`); and a triangular face at the edge of the spread.

PR 11261 has the formulas, over a ball about the mean of the faces'
corners, which its review refuted: the number's rate depended on where a
face's seam lies.
