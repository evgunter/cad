---
id: a-thin-cap-is-refused-at-the-finest-tolerance
kind: issue
title: At the finest tolerance a cap up to 1e4 epsilon high is refused, or ends in a kernel bug, on a sphere and a spheroid
status: open
opened: 2026-12-27
priority: P2
cost: M
---

## The finding

At ε 1.37e-12 a slab that takes a cap of 20 to 10 000 ε off a solid ball or
spheroid, square to its axis, is often refused under ∪, ∩ and ∖ alike. At
1e-9 every one of the same poses builds. Measured with the slab over each
pole, at nine heights:

- a sphere of radius 1: all build. Of 1.5: four heights of nine end in
  `ResultInvalid`, over either pole. Of 7.3: all do.
- a spheroid of about the same size, its radii a tenth apart: the same over
  the north pole. Over the south pole some end in `Escalated` (a
  coincidence) and some in `JoinDesync` ("a site lies on no component of its
  section"), a kernel bug's refusal, and that also at a radius of 1.

A cap `h` high on a ball of radius `r` has a rim of `√(2rh)`, where the wall
is `√(2h/r)` steep, so a height rounded by one unit in the last place moves
the rim along the wall by that over the steepness: some ε at these sizes. The
gap read goes as `1/√h`, and ends in `JoinDesync` where it passes ten ε, as on
a cylinder's side. Its figures and that refusal's words are at
`work/boxfinish/a-shallow-overlap-on-a-cylinder-refuses-as-a-join-desync.md`.
This row is the caps that end in `ResultInvalid`, whose rim's image is read
against the edge by the same gap (`MapResidual`).

## What would close it

The rim and the edge on it read from one height, so that no rounding parts
them, or a refusal that says the cap is too shallow for this size to be read;
with the row `a_thin_cap_comes_off_either_pole`
(`crates/sweep/tests/a_spheroid_is_cut_by_a_plane_face.rs`) run at the
finest tolerance too.

