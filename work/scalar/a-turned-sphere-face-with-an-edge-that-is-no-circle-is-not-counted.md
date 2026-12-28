---
id: a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted
kind: issue
title: The faces of one sphere, each turned round, pass tier 3 where the region has an edge that is no circle
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-27
pr: 11763
---

Check 6 counts how often the faces of a seam region claim their sphere
(`crates/topo/src/props.rs`, `read_seam_regions`; the count is
`geom_brep::props::sphere_region_cover`). The count reads the region's loops
through `geom_brep::props::seam_loops`, and `read_seam_regions` takes that read
with `.ok()`. By reading, `seam_loops` refuses a loop with an edge that is no
circle, so such a region has no count, and nothing reports that it has none:
neither check 6 nor the measurement's `seam_refusals`.

A lune's own loop passes both poles and says no side, so nothing else reads
these faces' bits. `crates/geom-brep/README.md` promises the count for every
region of two faces or more.

## A body that passes

The unit ball in two lunes, less a rod of radius 0.2 whose axis is horizontal,
0.3 above the centre, and crosses both of the lunes' boundaries.

| Body | Tier 3 | Volume |
|---|---|---|
| as built | passes | 3.951830 |
| both sphere faces turned | **passes** | **4.425750**, more than the whole ball |
| the same rod through the centre, whose edges are circles, turned | refused, `SeamRegionOvercovered` | |

The first two volumes sum to two balls, so the sphere is claimed twice. The
result is the same on `3bdb6d134bf` and on the head of PR 11343, whose review
found it (default ε, `f64`, 2026-12-26).

The red row is
`seam_region_cover_census::a_ball_drilled_across_its_seams_with_its_sphere_faces_turned_is_refused`,
at `f622a1b752` on
`scalar/review-a-torus-face-of-arcs-is-counted-by-its-closed-form-a`. It takes
about 69 s in debug, so it belongs to the slow set.

P1, as a gap in a design page's promise, and not P0: the turned body is made by
hand, and no verb or import is known to make it. An importer that takes a face's
sense from a file has not been tried.

## What a fix has to do

**The sound drilled ball builds today, so refusing whatever `seam_loops` cannot
read is no fix.** The count has to read a loop whose edges are not all circles,
as the measurement of the same faces already does, and only what it still
cannot read is reported. A spheroid's regions go through the same `.ok()`, and
have the same question for an edge that is no parallel and no meridian.

## Measured on the fix (2026-12-26, `f64`, ε 1e-9)

A region whose circles are not read is counted by its faces' areas, as a
torus's is (`geom_brep::props::quad::region_cover_by_area`). The lane reads a
lune through both poles, and under its bit: turned, its claim is the rest of
the sphere.

- **The row's ball**, turned, is claimed twice and refused, by check 6 and by
  the measurement alike. So is the ball with its rod off to one side, tilted,
  over one pole or both, and with two rods; with four lunes it is claimed
  four times.
- **One face turned alone** is check 4's lamina, as before. The measurement
  answered −0.237 for it, and refuses it now (`SeamRegionSensesDisagree`).
- **A region with one pole inside or none**, turned, was refused before by
  its poles, and is counted too.
- **A spheroid's region with such an edge**: tier 3 refuses every spheroid
  body by its kind, and the measurement refuses this one so, so nothing passes.
- **A pinched region of two faces**: no body has one
  (`work/measuredoor/a-pinched-seam-region-has-no-witness.md`). The count by
  areas would read it.
- **Over a box** no Boolean builds such an edge: the cut refuses with
  `NoLane` at `Interval` and at `Sym`.

## Closed

PR 11763 counts such a region by its faces' areas, as a torus's is, so turned
faces are refused. A sound ball with a slot in the band across its faces' seam is
refused with them:
`a-slot-in-the-band-across-a-seam-is-refused-since-the-count-cannot-tell-its-bits`.
