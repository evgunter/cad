---
id: a-measure-is-read-where-its-faces-carriers-are-stored
kind: issue
title: A distance is read where its faces' carriers are stored, and two axes that meet kilometres off their pins are 0 apart
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**The rule** is ERROR-DESIGN E3: a measure between two parts is one
number that is true, to within ε, of every point it speaks for, or it
refuses. This row is what the code does instead.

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

**To build.**

- The spread along the tilt `n_b − (n_a·n_b)·n_a`, never normalized, from
  each face's cover, over what the measure speaks for. A radius about a
  point is the wrong shape: a 2 m × 20 mm beam rolled 1.75e-8 rad about its
  length moves 0.18ε at its edges, and a radius charges it 17.5ε.
- The mean, at the face's area centroid. An error in the centroid moves
  the number by at most the tilt times that error, so where there is no
  closed form a sum serves. At a dual scalar the rate is the mean's.
- `gap` over its inner face alone. An assertion minted for a finding takes
  the order of the two faces that reads.
- `miss` as a primitive, and `distance` between axes only where they are
  parallel. `miss` has to read wherever the kernel records `AxesMeet`, which
  decides "not parallel" over the operation's region, and may ask nothing
  about where the lines pass closest. The two have to share that reading,
  or `miss` one that is no stricter. `axes_parallel` and the `coaxial` flag in
  `checks/at_rest.rs` go, since they tell apart the two things that one
  `distance` means today.
- The mark on a stackup's row says that the parameter leans the parts, and
  at what lean the measure ends.

**Rows it has to carry**: a turned and an extruded disc, alike in verdict,
number and rate; a chamfered corner; a turned 100 mm flange over a 1 mm
plate at 8 to 14ε per metre, which reads; two struts of one radius at 20°,
each cut back four radii from where their axes meet, whose `AxesMeet` rows
`Miss = 0` quiets (run on main at `6bb968ad790`: recorded, and refusing at
`Error`); and a triangular face at the edge of the spread.

PR 11261 has the formulas, over a ball about the mean of the faces'
corners, which its review refuted: the number's rate depended on where a
face's seam lies.
