---
id: equally-wide-leaned-posts-refuse-at-interval-under-1e-9
kind: issue
title: Two posts of one circle leaned apart may refuse at the enclosure scalar under a tolerance of 1e-9, where round rods build
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by `lathe/boolean-elliptic-wall` on 2026-12-28, building
`an-elliptic-wall-of-its-partners-width-has-no-bisector`.

Two posts of one circle leaned apart, at `Interval`, refuse by name where the
tolerance is small, and `f64` builds every one:

- **Random leans up to 0.8 and random seams**, union and meet, 70 operations at each
  ε: none refuses at 1e-9, 1e-8 or 1e-6; some do at 1e-10 (five seen in a run that
  was cut short); 64 do at 1e-11.
- **The four pairs of `LEANS`**
  (`crates/sweep/tests/walls_as_wide_as_each_other_cross_at_two_nodes.rs`), seams at
  0.7 and 1.1: the fourth refuses at 1e-11 and 1.5e-11 and builds from 2e-11; all
  four refuse at 1.37e-12.

Two equal round rods at 0.4, 0.9 and 1.3 rad build at 1.37e-12. The refusals are
`CrossingInsertion` (`MappedSource`, `EndpointEnd` and `SurfaceResidual` checks) and
an escalation at a seam.

**Where the width is.** In where a seam or a rim crosses a plane of the section. Its
parameter there is as wide at ε 1e-11 as at 3e-11, so nothing about ε wide goes in;
the residual in the refusal tracks ε because the first one past the band is the one
reported. Of the fourth pair's crossings most are 4e-13 to 3e-12 wide and the worst,
on a seam of the second post, 5e-12. The end's residual is about twice that. A seam
meets a plane at a shallow angle (its direction's part along the normal is 0.19
there), and the parameter is the plane's own width over that. The normals of the
planes (`CylinderCylinderPose::node_planes`,
`crates/geom-brep/src/pair_section/cylinders.rs`) are up to 4.7e-13 wide, where a
round pair's are at most 8e-15: they are the cross products of the conics' own
vectors, and each input enters many times.

**A lead.** With `c` the cross product of the axes and `g` the gradient of each
wall's own linear form, `v (c·u) a/b − u (c·v) b/a` on an elliptic wall and `a × c`
on a round one, the normals are along `g₁ + g₂` and `g₂ − g₁`. So formed they are up
to six times narrower in the four pairs, and the axis's own crossing of the fourth
pair's shallow plane 1.8e-12 wide for 8.7e-12. That moves the threshold and does not take it to 1.37e-12. And it is not free: where
the widths differ within the band, those planes do not hold the conics exactly, as
the present ones do. The semi-axes and the frame as they come in have a part as well.

`posts_of_one_circle_combine_at_the_enclosure_scalar`, in the same file, runs the four
pairs: it holds them to the results at `f64` from 1e-9 up, and pins the refusal at
1.37e-12.

**Done when** the row holds its results at 1.37e-12.
