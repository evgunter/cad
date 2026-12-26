---
id: two-axes-that-would-meet-far-off-the-pins-read-zero-apart
kind: issue
title: Two axes that would meet far off their pins read zero apart, and an assertion of at most 1 mm holds over pins 10 mm apart
status: open
opened: 2026-12-25
priority: P1
cost: M
design: true
---

**What happens.** `distance` between two axis poses (`pose_distance`,
`crates/editor-core/src/eval/measure.rs`) reads the axes as whole lines.
Where they are parallel over their faces it answers their separation
there. Where they are not, it answers the length of their common
perpendicular, which is 0 for two lines that meet, however far off the
pins they do.

**Run** through the Python API at ε 1e-9: two pins of radius 2 mm that
stand 10 mm apart, the second leaning toward the first by θ, and two
assertions over the distance between their axes.

| pins | θ | distance | at most 1 mm | at least 9 mm |
|---|---|---|---|---|
| 1 cm long | 1e-6 | 0 | holds | violated |
| 30 cm long | 1e-10 | 10 mm | violated | holds |
| 30 cm long | 4.1e-8 | 0 where the tilt is levered at the sum of the faces' reaches, refused in band where it is levered at the ball holding both | holds, or refused | violated, or refused |

The axes of the first row meet 10 km away. No point of either pin is
nearer than 6 mm to the other. So an assertion that the pins are close
holds, one that they are apart is violated, and both are the wrong way
round for whoever wrote them about the pins.

**`distance` between the two cylinder faces refuses the same pose** as
not parallel, because there is no one number to give. The two readings of
one pair disagree on whether there is an answer.

**The text that it follows.** The code does what it says it does:
- `pose_distance`'s doc: "their separation where the pose's axis verdict
  reads them parallel, else the length of their common perpendicular. It
  is zero exactly where the axes are one line or meet."
- `crates/editor-core/CHECKS.md`, the table of what says a row: "a centre
  on an axis, two axes meeting or one" is quieted by "`Distance` between
  the poses the carriers have, two axes read parallel".
- DESIGN `[assertions.quiet]`: "poses that coincide (a centre on an axis,
  a vertex on a split's plane)" are said by "`Distance = 0` between those
  poses".

**The question.** What `distance` between two axes that are not parallel
answers. Options, in no order:
- **Keep the lines' distance.** It is what the text says. The assertion
  is then about two lines, and nothing tells its author so.
- **Refuse, as the faces do.** Then two axes that do meet, at a right
  angle say, have no distance, and an assertion that they meet cannot be
  written this way.
- **Refuse where the axes come nearest outside the session box.** The rows
  above refuse and axes that meet on the parts still read 0. Its
  weakness: axes that meet inside the box but far off both pins still
  read 0, so an "at most 1 mm" can still hold for pins 10 mm apart.
- **Read the axes over their faces' run**, as a distance between two
  segments. A pose would then answer for an extent, which an axis read
  off no face does not have.

Rows that any answer moves:
`eval::measure` `r1_probe_two_meeting_axes_read_zero_and_not_parallel`, and
`atrest_operation_rows_quiet` `r2_probe_meeting_axes_do_not_say_coaxial`.
