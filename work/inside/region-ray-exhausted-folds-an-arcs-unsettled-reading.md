---
id: region-ray-exhausted-folds-an-arcs-unsettled-reading
kind: issue
title: RegionRefusal::RayExhausted folds an arc's unsettled reading (a per-edge limit) into the walk's exhaustion, so the solid door routes it as GRAZED with the move recourse
status: closed
opened: 2026-11-25
priority: P1
cost: M
pr: 8919
branch: inside/region-arc-unsettled
closed: 2026-12-10
---


Found in the delta review of PR 7748 (lane `inside-contain-small`),
which made a curved face's region exhaustion the solid door's
`PointInSolidError::RegionRayExhausted { face }`.

## The finding

`RegionRefusal::RayExhausted` (`crates/topo/src/region.rs`) has two
sources:

- `region::walk`: no path of the walk settled
  (`ray_walk::NoRaySettled`). This is an in-band reading of the point,
  and moving the point or the geometry is the repair.
- `region::circle_edge_hit`: `ConicHit::Unsettled`, one arc's own
  reading (`ConicArc::hit`) left the point unplaced, for example an
  ellipse edge's span walk running out of budget. This is a limit of one
  edge's reading, like `Uncrossable`, which the solid door states as
  `EdgeCarrierUnsupported` with `NOT_YET_ENDING`.

Both arrive as `RegionRayExhausted`. They are routed as the walk's:
`in_band`, census `WitnessGrazed`, validate `GRAZED` with
`MOVE_RECOURSE`, and the Boolean's `NoRaySettled` text.

## The two readings

- **Leave as is:** `circle_edge_hit`'s doc says that on a circle the
  nearest foot walks nothing, so `Unsettled` "does not arise". If so,
  only the walk feeds the arm, and the fold is harmless.
- **Split:** wherever an arc can answer `Unsettled` (an ellipse, or a
  conic the hit reads by a bounded walk), its refusal is a per-edge limit
  with its edge in hand. It should be `RegionRefusal::Unreadable`, or an
  arm of its own carrying the edge, read as a limit (`NOT_YET_ENDING`),
  not as an in-band graze whose recourse is to move the geometry.

## The repair

Decide whether `ConicHit::Unsettled` is reachable from `circle_edge_hit`'s
callers (sphere, torus and ruled `on_edge`). If it is, give it a per-edge
refusal and route it as a limit.

## 2026-12-06 — re-banded P1 (HELDRECORDS `stack-land`, PR 7481)

The P1 row `work/inside/a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan.md`
is now parked on this one: its `ball ∖ tube` refuses here (pinned in
`a_tube_ending_on_a_ball::a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube`).
A blocker takes the band of what waits on it.

## 2026-12-07 — more poses reach it (HELDRECORDS `rim-wrap`)

Since `heldrecords/rim-wrap` built the parting at a wrap edge, these poses
get past the parting's joins and refuse `EdgeInFace { gap:
Unread(Some(Curved(RegionRayExhausted { face }))) }` from `holding`'s
reading of a later arc's piece in a sphere face. The face is one the
parting has just given a slit or a division at the seam vertex:

- all six inside poses of `ball ∖ tube`
  (`a_tube_ending_on_a_ball::a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube`),
  the upright ones newly;
- the poled ball less the keel turned 1.2 about `x`, and the revolved
  ball less the keel turned 0.3
  (`a_closed_rider_lying_in_a_face::a_rim_on_a_sphere_divides_its_face`).

Which source feeds the arm here (the walk's `NoRaySettled`, or an arc's
`Unsettled`) was not split out.

## 2026-12-07 — what those re-pins can see (HELDRECORDS `rim-wrap`, review)

The eight `RegionRayExhausted` re-pins above (six `ball ∖ tube` poses,
two sphere keels) assert only the refusal. They cannot see the parting
surgery that ran before it, whether its join chose the right pass or
its division was sound, because the boolean refuses before the result
is read. Once this row lets those poses build, each wants its solids,
records and tiers pinned, and the pass choice is checked there for the
first time.

## 2026-12-10 — measured: the walk fed every pose; an arc's `Unsettled` is not reached (INSIDE `inside/region-arc-unsettled`)

**Which source.** Instrumented at every constructor of the region
refusal (`region::walk`'s, `sphere_region`'s and `ruled_region`'s
walk exhaustion, `circle_edge_hit`'s `ConicHit::Unsettled`, and the
solid door's spline arm): all nine exhausted readings across the six
`ball ∖ tube` poses and the two sphere keels were `sphere_region`'s
own walk. No arc's `Unsettled` arose.

**Why the walk settled nothing.** Each face read was one the parting
had just slit: its boundary was one rim arc's two coincident copies,
one carrier and one span, run opposite ways (e.g. edges `1v3` and
`10v1`, curves `10v1` and `9v5`), and the point, a later arc's piece,
lay on their circle off the slit's span. Every great circle through it
met the two copies at one point, a tie (`Graze`, 38 to 64 rays per
reading), or met nothing (`Unread`). The repair is on INSIDE's ground:
`region::mark_slits` marks a slit's two edges at the boundary
(`Curve3::same_content_by` on stated values, same cycle, opposite
runs); the boundary pre-pass reads them, no path crosses them, and a
face of slits alone covers its surface. The schedule of paths is
unchanged (a slit's points stay aimed targets), and each path reads a
subset of its old crossings: a path that settled settles the same way,
its closest crossing still certified against every other, and a path
that grazed only on the slit's tie may now settle. Both sphere
keels now build at their closed forms (one solid, tiers 1, 3 and 3′,
two edge–edge records each); `ball ∖ tube` moves on to the parting
(`work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md`).

**Is `ConicHit::Unsettled` reachable?** Not on any input measured. A
circle's foot is its nearest point in closed form
(`Curve3::foot_is_nearest`), so its span walk never runs; the sphere
and torus doors admit no ellipse. Only the ruled door hands
`circle_edge_hit` an ellipse, and there the walk's refusal surfaces as
`Unsettled` only where the carrier reads the point on at its foot
(`SpanRefusal::Place`) while the span's ends read it past: a carrier
that refuses outranks it (`SpanRefusal::Both`), and a point on the
carrier at a clamped end reads `End` first. 300,000 random readings of
thin ellipse arcs (`b/a` from `1e-1` to `1e-6`, random spans, points on
the carrier past the span and up to `2ε` off it) gave `Carrier`,
`Off`, `End`, `On`, in-band margins and 135 walk straddles, and no
`Unsettled`: kept as the `#[ignore]`d row
`splitting::containment::tests::no_thin_ellipse_reading_measured_is_unsettled`
with its run command. The claim is measured, not proved: no gate can
guard it, since an input that reached the arm would be its witness.
The planar loop walk's twin of this arm is
`work/inside/the-planar-loop-walk-reads-an-ellipses-unplaced-reading-as-off-the-edge.md`;
the slit pairing's scalar dependence is
`work/inside/a-slit-is-not-paired-at-the-symbolic-scalar.md`, and its
two homes with the seam rule
`work/inside/seams-and-slits-are-two-homes-for-an-edge-the-face-lies-on-both-sides-of.md`. So the fold is the item's "leave as is" reading;
`circle_edge_hit`'s doc now states where the arm would arise.
