---
id: a-band-surgerys-corner-on-a-seam-circles-axis-is-placed-at-the-stretchs-middle
kind: issue
title: shell's strictly_inside places a counterpart corner by its param_near angle with no gap read, so a corner on a seam circle's axis would be placed at the stretch's middle at f64 and refused at the box lane
status: open
opened: 2026-12-14
priority: P3
cost: E
---


Found by CONIC's `conic/axis-nearest` sweep of `Curve3::param_near`'s
readers (2026-12-14). Suspected from the code, not measured: no row
reaches it, and it may be unreachable.

`topo` `shell.rs` `strictly_inside` (about line 3642) reads a
counterpart corner's projection onto a seam stretch as
`stretch.carrier.param_near(corner, mid_param(s0, s1))` and accepts it
where `Span::place_param` reads it `Inside`. Nothing reads the corner's
gap at that parameter. `along` (about line 3677) then takes the same
parameter for a guest corner (`p_ga`/`p_gb`, the calls near lines 3248,
3289 and 3300) as a scaffold edge's end, passed to `mekr`.

For a corner on a seam circle's axis, the angle is undefined
(`Curve3::equidistant`). `f64` reads `mid_param(s0, s1)` exactly, which
places `Inside`, so the seam is split at its middle as if the corner
projected there. The box lane reads a whole turn, which does not place
`Inside`. One lane answers wrongly and the two lanes part.

It is probably not reached. A meridian seam's axis is normal to the
meridian plane, and an offset corner lies in that plane, away from the
centre unless the thickness equals the radius. **The repair to weigh:**
read the corner through `Curve3::foot_within`, or refuse where
`Curve3::equidistant(corner)` holds, as `Curve3::nearest` now does.
