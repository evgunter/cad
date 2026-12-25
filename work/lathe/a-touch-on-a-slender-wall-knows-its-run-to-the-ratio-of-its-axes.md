---
id: a-touch-on-a-slender-wall-knows-its-run-to-the-ratio-of-its-axes
kind: issue
title: A block that touches a slender elliptic wall can refuse at a coarse tolerance, since the wall's run from the ruling is known only to the ratio of its axes
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by `lathe/boolean-elliptic-wall` (PR 10976). `chart_first_exit`
(`crates/topo/src/boolean/mod.rs`) levers a touch's second order at how far
the wall runs from the touching ruling. It reads that as a chart angle, times
a rate that lies between the section's two semi-axes, so the run is known
between two ends that are apart by their ratio, and the sagitta between two
ends apart by its square.

At an ε of 1e-6 the unit disc extruded along `(3, -2, 0.65)`, about 5.6 to 1,
against a block that touches it along the ruling at the angle 1 amid the wall,
shows a sagitta at the far end and none at the near one, and refuses
`TangencyUnsupported`. Along `(2, -5, 1.5)`, about 3.7 to 1, the near one is
in the band and it escalates. The upright twins build. At 1e-9 and 1.37e-12
all build.

A rate read over the angles that the run spans, in place of the whole
section's, would bring the two ends together.

**Done when** the two build at 1e-6, and
`a_block_that_touches_an_oval_wall_at_its_seam_combines_as_its_twin`
(`crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`) holds
them with the others.
