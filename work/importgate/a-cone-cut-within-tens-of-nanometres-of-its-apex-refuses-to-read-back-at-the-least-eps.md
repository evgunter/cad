---
id: a-cone-cut-within-tens-of-nanometres-of-its-apex-refuses-to-read-back-at-the-least-eps
kind: issue
title: At the least ε a cone cut in a hyperbola within tens of nanometres of its apex refuses to read back
status: open
opened: 2026-12-26
priority: P4
cost: M
---


Found by `importgate/conic-cut-cones`, in a draw of cones (radius 0.4 to
1.6 m) cut once by a plane that passes the apex at a distance drawn between
1e-13 and 1e-3 m, written by `step_export` and read back in the same
process.

At ε 1.37e-12, 24 of the 116 that build and are written do not come back:

- 18, passing between 4e-10 and 4e-8 m: "a sphere or cone face whose
  boundary's winding about the surface axis its own geometry cannot state".
  Not traced; the walk's budget is the likely cause
  (`crates/geom-brep/src/chart_singularity.rs`, `walk_loop`: its steps are
  held to the carrier's speed over a whole knot span, and the ones beside
  the apex are far shorter);
- 2, at 2e-10 and 4e-10 m: the apex's distance to the edge does not settle
  (`sampled_near`, the same file);
- 4 past the pass, in the edge's build: the section's certificate or
  its component.

At 1e-9 all 156 come back, and at 1e-6 all but one of 148. (Of those that
come back, 16 and 29 have a volume outside the two bodies' pads, which are
zero there. Each cut passes the apex by less than a quarter of ε. Against
the closed form the native volume is exact to rounding, and the imported one
is off by at most 5.6e-11 m³ and 1.8e-8 m³: under 0.05 ε times the cone's
radius times its height, so within what ε allows. Main reads the same ones
back so.) Tier 3 passes
the same faces unread at rest
(`a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt`), so
the Boolean builds what import then refuses.

## Done when

The walk and the distance read such an edge, by a bound that follows the
curve inside a knot span, or in closed form for a conic.
