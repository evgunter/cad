---
id: a-conic-through-a-spheres-pole-beside-a-spline-arc-has-no-azimuth-rate-in-the-volume
kind: issue
title: A sphere face trimmed by a circle through its pole and by a spline arc has no volume: the quadrature lane reads the conic's azimuth off its own radial, zero at the pole
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by `sectarms/a-loop-on-a-spline-chart` while closing
[[a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart]].
**Read from the code; no body was built that reaches it.**

A sphere face with an edge that is no meridian or rim, and a spline edge,
is measured by the quadrature lane
(`crates/geom-brep/src/props/quad/rotational.rs`). A net with an end on the
pole reads its azimuth's rate there off the image's reduced radial
(`RationalEdgeQ::with_radials`). A conic with such an end does not:
`conic_rate` reads `u′ = (x·y′ − y·x′)/(x² + y²)` of the circle's own radial,
which vanishes at the pole, so the edge's entry reads no turn and the face
refuses `QuadratureUnsupported`, "a projected edge whose chart speed or turn
reads no enclosure". The image itself has the reduced radial
(`pcurve_cache::projected::PoleEnd`), and its mesh speed is a closed form.

A pose to try: a ball with its poles on a post's wall
(`sweep` `a_ball_with_its_poles_on_a_posts_wall_builds`), then cut by a plane
through one pole that holds neither the axis nor the pole's tangent plane.

## Done when

That body, or one like it, measures at its volume at each ε, or the row says
that no body reaches the reading.
