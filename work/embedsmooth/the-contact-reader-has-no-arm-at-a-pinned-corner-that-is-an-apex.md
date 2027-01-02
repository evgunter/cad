---
id: the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex
kind: issue
title: At a pinned corner whose wall's normal turns with the approach (an apex), the contact reader reads no crossing arm, so the corner's rims are unread
status: dispatched
opened: 2026-12-20
priority: P1
cost: M
---


**What happens.** A corner pinned through three or more sections at
v-degree 2 or 3 (`a_corner_pinned_through_three_sections_builds`,
`crates/sweep/tests/pinned_corners_build.rs`;
`a_corner_pinned_through_a_cubic_solve_stays_one_point`) and
the partial revolve's hinge (`a_sweep_turning_about_a_profile_edge_builds_its_wedge`,
`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`) build walls
whose rims run into the pinned vertex. The contact reader reads those
rims against their caps piece by piece: every piece off the vertex is
decided off zero (least sine 0.996–0.998 at depth 8–9) but no piece is
decided, because the crossing arm (`WedgeWalk::crossing_arm`,
`crates/geom-brep/src/edge_wedge.rs`) is unread: the wall's chart
cells bound no curvature at the collapsed side, so `chart_arm_over`
(`crates/geom-brep/src/curvature_arm.rs`) returns none. Each rim is
refused at rest (`SliverDihedral { check: Span }`, `contact_crossing`,
margin `Invalid`).

**Why this is a design question.** Here the corner is an apex: with
`S_v` carrying the factor `(u − u₀)` the normal tends to
`S_u(u₀, v) × S_uv(u₀, v)`, whose direction turns with `v` at v-degree
two and up, so the wall's normal at the vertex depends on the approach
and its curvature is unbounded there. No arm over the whole rim bounds
the wall's curvature from below, so a crossing levered at the face's arm
(D1's reading) has no length at the vertex. The crossings are decided
everywhere off the vertex; what is open is which arm a crossing beside
an apex is levered at, the question
`the-reader-and-d1-read-a-cones-ruling-with-different-arms` asks of a
cone's apex.

**Probe.** Branch `embedsmooth/unread-refusal-dbg2` (probe prints in
`classify`, `end_read` and `WedgeWalk::contact_class`), hosted probe run
50681253063: on `a_corner_pinned_through_three_sections_builds`, the
failing rims print `arm=None` with pieces reading
`pos≈0.996, neg≈−1.0` at depth 8, and the end pieces
`pos=0.0, mag=inf` (the norm's bound unbounded at the vertex).

**The partial revolve's hinge is no apex in what it means to build.** Its
unread wall is a flat fan, built an ulp off its plane:
`a-wall-a-motion-keeps-in-one-plane-is-built-off-it-by-rounding`. The rows
pinned through three sections and through a cubic solve are apexes.

## Read 2026-12-26 (nothing run)

Why does one bad corner cost the whole rim its arm? Because a spline chart's arm is read once an edge.
`WedgeWalk::crossing_arm` (`crates/geom-brep/src/edge_wedge.rs`) calls `chart_arm_over`, which reads the
cells about the edge's middle with half the edge's length as slack, so cells along the edge count as at
distance zero. `ChartArmCells::arm_within` (`crates/geom-brep/src/offset_meters.rs`) then answers
`Unbounded` for the whole question at the first such cell whose finer pieces still bound no curvature. The
pieces away from the vertex lose their arm with it. An analytic face's arm is not read so: the reader folds
it over each piece (`crossing_arm`'s own doc), and a cone's ruling already closes at its apex one order down
(`Closes::Apex`, `end_read` in `contact.rs`). So two questions can be parted: a chart's arm per piece, which
would likely give the pieces off the vertex theirs, and the arm of the end piece, which is the design question. The
row on a cone's ruling that this one cites was closed on 2026-12-23 (PR 9695).

## 2026-12-26: dispatched as a build, no longer a design question

C7's two lengths (PR 11142) ask for one piece past the band to one side,
and for a bound within eps to the other over every piece. No arm has to be
chosen for the piece at the apex: it need not be decided to cross, only to
lean the other way by no more than eps. So what may be missing is the arm
of the pieces off the vertex, read per piece, and a bound on the end
piece's lean. This is the orchestrator's reading and nothing was run; the
lane checks it first. Over PR 10403 the rows pinned through three sections
and through a cubic solve still refuse with the refusal at rest applied
(probe 51955160386). Branch `embedsmooth/apex-arm`, stacked on PR 10403.
Tier: single, full, since it admits creases that were unread.
