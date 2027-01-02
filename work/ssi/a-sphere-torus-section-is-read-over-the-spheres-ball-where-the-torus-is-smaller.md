---
id: a-sphere-torus-section-is-read-over-the-spheres-ball-where-the-torus-is-smaller
kind: issue
title: sphere × torus: the section is searched in the sphere's ball even where the torus's is smaller, and a small handle on a large ball refuses at a coarse ε
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by `ssi/region-bounds-the-search` (2026-12-26), which gave the
torus pairs' public doors the pose's own ball in place of a caller's box.

## What

`SphereTorusPose::ball` (`crates/geom-brep/src/pair_section/torus.rs`) is
the sphere's ball always. A torus lies in the ball of radius `R + r`
about its centre, which also holds the section, and `TorusTorusPose::ball`
takes the smaller of its two. The ball's diameter is the march's feature
extent, so it sets the widths limb 3 tries.

The teapot's handle (`R = 6/256` m, `r = 1/128` m) against its belly
(radius `5/64` m), at ε 1e-6: limb 3 is undecided, margin 1.306e-6 m in
the band `(1e-6, 1e-5)`. Read at the handle's own extent, 0.0625 m, as the
row's box named it before, both loops certify. The section value's carry
marches over the same ball, so a body refuses there too.

## Done when

The pose holds the smaller of the two balls, and
`sphere_torus_ssi::the_teapots_handle_meets_each_belly_sphere_in_two_certified_loops`
runs at ε 1e-6, where it stands down now.
