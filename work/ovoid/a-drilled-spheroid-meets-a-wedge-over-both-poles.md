---
id: a-drilled-spheroid-meets-a-wedge-over-both-poles
kind: issue
title: No row cuts a drilled spheroid by a wedge that runs over both its poles, as one does a drilled ball
status: open
opened: 2026-12-27
priority: P2
cost: E
refs: [11362, 11690]
---

`a_ball_drilled_through_its_seam_meets_a_wedge_over_both_poles`
(`crates/sweep/tests/a_wall_drilled_through_its_seam.rs`) cuts a ball whose
face has holes and whose cut runs through both poles. A spheroid's face takes
the same closed form and, since PR 11690, the same point reader
(`TrimChart::revolved`, `crates/topo/src/spline_trim.rs`), and the made lunes
of `with_two_poles` (`crates/topo/src/spline_trim/side/revolved_rows.rs`) ask
its side on both. No row asks it of a body that a Boolean built.

The row's hole is round, and no Boolean cuts a spheroid by a cylinder
(`a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face`). A
square peg through the seam has plane faces alone, as the wedge has, and a
plane cuts a spheroid now
(`a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch`), so
that body should build. That is by reading; no such cut was run.

**Closes when** a prolate and an oblate spheroid, each with a square hole
through its seam, take the wedge in every op as the ball does, or what refuses
them has a row of its own.

Left over from SCALAR's note on `a-spheroid-face-is-read-by-every-reader-at-rest`.
