---
id: a-wall-a-motion-keeps-in-one-plane-is-built-off-it-by-rounding
kind: issue
title: A wall that a motion keeps in one plane is held as a spline net that is flat only to rounding, so it is read as an apex
status: parked
opened: 2026-12-26
priority: P0
cost: E
blocked_on: [the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex]
---

Split from `a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`,
whose other half (the tangent held at a pinned corner) is built.

**What happens.** A corner pinned by a turn whose axis is square to one of
the sections' straight segments keeps that segment in its plane, so its wall
is a flat fan about the corner. The wall is held as a spline net whose points
round off the plane, so the net's normal is read as turning with the approach
to the corner. With an unread edge refused at rest the body refuses on the
fan's rims (`SliverDihedral { check: Span }`).

**The one test that shows it is the lucky pose.**
`a_sweep_turning_about_a_profile_edge_builds_its_wedge`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`, v-degree 2 through
three stations) has its fans at `z = 0` and `z = -0.3`. The stations put every
point of the second at `-0.3` bit for bit, and the solve, which takes each
coordinate apart (`skin_with`, `crates/sweep/src/skin.rs`), hands back
`-0.29999999999999993` for the middle ones.

**In a pose square to no axis every such wedge refuses, solve or none**
(measured 2027-01-02, `f64`, default ε, on `embedsmooth/pinned-neighbours`
with the refusal applied), since the sections' own points round off the plane:

| Body, turned to a generic pose | Edges refused |
|---|---|
| the square turned 0.5 about its edge, two sections, v-degree 1 | 2 |
| the same through three sections, v-degree 1 | 4 |
| the same through three sections, v-degree 2 | 4 |
| the sweep above | 6, where its own pose has 3 |

`a_sweep_turning_about_a_tilted_profile_edge_builds_its_wedge` holds the last
without the refusal. So this is a plain wedge's loss, and not a rounding of
one solve.

**It is not the held tangent's mechanism.** No control point of the fan is
held but the corner: they turn, and what is kept is a plane. No net of `f64`
points lies exactly in a plane that is square to no axis, so there is nothing
to write that would hold it.

**Passing a shared coordinate through the solve is not the cure.** It is true
(an interpolation of one value is that value) and it turns the one test green,
but it reaches only a plane square to a coordinate axis.

**What would cure it.** The fan is ill-read and not ill-posed. Its segments
are straight and share the corner `C`, so the wall is `C + u·d(v)`, and its
normal along a ruling is that of `d × d'`, which does not depend on `u` and is
off the plane's by the rounding alone.

**The arm at an apex cures it, with nothing in the stored net changed**
(measured 2027-01-02): with the refusal applied over `embedsmooth/apex-arm` at
93d88e7b737 merged with `embedsmooth/pinned-neighbours`, every body of the
table builds at 1e-9 and at 1e-6. So this row closes with
`the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`, whose lane
should keep the tilted sweep's row. Stating the wall as the plane it is
(`a-planar-pinned-loft-wall-is-emitted-as-a-spline`, LATHE) would cure it too,
and is a question about what a loft stores that this row does not need.

**Done when** the sweep builds with an unread edge refused at rest in both its
poses, and so does the two-section wedge in a tilted one.
