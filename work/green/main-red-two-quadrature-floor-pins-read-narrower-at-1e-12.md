---
id: main-red-two-quadrature-floor-pins-read-narrower-at-1e-12
kind: issue
title: main-red: two of review_r1_rational_probes' stopping widths read narrower than their pins at ε 1e-12
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Two rows of `crates/geom-brep/tests/review_r1_rational_probes.rs` fail at
`CAD_TOLERANCE_EPS=1e-12` on main at `b5a964706`:

| row | carrier | stopping width | pin |
|---|---|---|---|
| `probe_scale_extremes` (`:733`) | huge-cylinder | 2.1404052040627622e-8 | 3.298068401329e-8 |
| `probe_sphere_octant` (`:546`) | sphere-octant | 1.4938064747790727e-8 | 5.794444984153e-8 |

Both widths are narrower than the pin, and both runs still stop sound at
the work wall. The rows ask for a deliberate re-measure and re-pin where a
width moves. Which change moved them was not looked for. Both are green at
the default ε.

Replay: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep --test all --ignore-default-filter --no-fail-fast -E 'test(probe_scale_extremes) | test(probe_sphere_octant)'`.
Met by SCALAR's PR 10086, whose head gives the same two widths to the last
digit and changes nothing in the quadrature.

A third row of the file is red there too, at `CAD_TOLERANCE_EPS=1.37e-12` on main at `a1af15a715a` (2026-12-25), and reads
wider than its pin: `probe_quarter_torus`, 2.5900780201102973e-8 against 2.47593377735e-8. It stops sound at the work wall.

**2026-12-26** (`quad/area-refines`): at `CAD_TOLERANCE_EPS=1.37e-12` all three
rows read narrower with that branch than on its main (`4570df53a`), since the
least area that the width is divided by is greater, and are red on both.

| carrier | pin | main | the branch |
|---|---|---|---|
| huge-cylinder | 3.298e-8 | 2.184e-8 | 2.160e-8 |
| sphere-octant | 5.794e-8 | 1.597e-8 | 1.543e-8 |
| quarter-torus | 2.476e-8 | 2.590e-8 | 2.529e-8 |
