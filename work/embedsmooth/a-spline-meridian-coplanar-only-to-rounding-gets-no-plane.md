---
id: a-spline-meridian-coplanar-only-to-rounding-gets-no-plane
kind: issue
title: A spline meridian whose control points are one plane only to rounding (a moved dome, a meridian at 30°) gets no plane, so its pairs refuse as before
status: closed
opened: 2026-12-13
closed: 2026-12-13
priority: P2
cost: M
pr: 9186
branch: embedsmooth/banded-meridian
---


## Finding

Moved here from
`two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`
when that row closed (2026-12-13).

The dome of `crates/step-import/tests/fixtures/spline-pole/dome.step`,
asked pair by pair as two scopes, holds every pair at `f64`
(`a_spline_walls_pole_is_read_where_its_half_bands_meet::a_spline_domes_quarters_part_at_their_pole`).
It has not been asked with the body held as enclosures (`Interval`).

- **The pole-only pairs.** They read by the plane through the pole
  (`planes_through`, at a shared vertex alone). Whether that holds at
  `Interval` has not been measured.
- **The edge-sharing pairs.** They part by the plane their meridian
  lies in. `injective::spline_plane` builds that plane only where every
  control point of the edge is a point, one value for every member, and
  the points are decided coplanar exactly. On a net held as enclosures
  wider than a point (a moved dome, for one) it builds no plane, so
  these pairs would refuse `Uncertified { shared: Edge(_), arm:
  Departure }` at the depth floor beside the pole, as they did on main
  before. Reading them there needs a plane for every member of the
  family: a plane that holds the edge only to the band
  ([`Banded`], read by value) does not serve the corner beside the
  pole, whose reading needs the side's zero exactly.
- **A meridian off the axes.** The same test also refuses a meridian
  whose control points are coplanar in ℝ but not as stored. Take a
  meridian at 30°, its points `(ρ·cos 30°, ρ·sin 30°, z)` rounded to
  `f64`: generally no four of them lie on one plane exactly.

  The dome reads only because its meridians lie at 0°, 90°, 180° and
  270°, so its control points carry exact zeros. A revolved spline
  stated at any other quadrant boundary would refuse at its meridians
  as the dome did on main.
- **What a fix needs.** A plane for which, for every member, the
  meridian's side is zero exactly. One route is the face's own
  revolution: the side is a meridian of a surface of revolution whose
  axis the net states. That is not built.

## Measured (2026-12-13, lane revolved-plane, on `312fad6da9`)

Two witnesses, each the quarters loop of
`a_spline_domes_quarters_part_at_their_pole` run on another body, every
pair asked (not stopping at the first):

- **The dome at 30°**: `spline-pole/generate.py` with every
  `CARTESIAN_POINT` and `DIRECTION` turned 30° about `z` before it is
  written (the meridians at 30° and 210°, the knot-line meridians at
  120° and 300°). Both pole-only pairs hold (11 splits). All four
  edge-sharing pairs refuse `Uncertified { shared: Edge(_), arm:
  Departure }` at about 1,003 splits.
- **The dome moved**: `dome.step` finished, then `AtRestBody::moved_by`
  the oblique motion of `crates/sweep/tests/a_moved_body_keeps_its_verdict.rs`
  (a turn of 0.7 about `(1, −2, 0.5)`, then a shift), at `f64`. Both
  pole-only pairs hold (23 splits). Two edge-sharing pairs refuse
  `Uncertified { Edge, Departure }` (about 1,005 splits). The other two
  refuse `Budget` at 4,096 pairs.
- **`Interval` is not reachable.** No door imports a body at `Interval`
  (`crates/step-import/tests/poles_inside_a_seam_region.rs:234` says
  so), and the native revolve builds no spline profile: nothing in
  `crates/sweep/src/revolve/` makes a `Nurbs` surface. A moved dome at
  `Interval` has no builder to ask.

**The stored meridian is in no plane.** At 30° the four control points
`(ρ·cos 30°, ρ·sin 30°, z)` rounded to `f64` have
`det(P₁ − P₀, P₂ − P₀, P₃ − P₀) ≈ 2.0e-17` exactly (rational
arithmetic), not zero. At 120° it is about `7.4e-19`. A plane that a
revolution states holds that edge only to rounding, as any other
plane would. The net states no axis either: `Surface::axis_line` and
`Surface::frame` are `None` for a `Nurbs`, and step-import reads no
`SURFACE_OF_REVOLUTION`. So the route "the plane from the face's own
revolution" gives no exact zero on the stored edge. It ends up as the
concession below with a different choice of plane.

**What reads them, measured as a probe.** In a local probe,
`spline_plane` built its plane through the midpoints of all control
points with the exact coplanarity test skipped. That is unsound: the
edge is marked on the plane by membership, with no allowance for how
far it lies off. Every pair of both witnesses then held within 100
splits, the moved dome's two `Budget` pairs included. So all eight
refusals come from the missing plane alone.

## The fork (not built)

Every sound route is a design choice. The lane stopped here, as its
brief said to.

- **(A) A plane holding the edge to a stated distance, conceded at the
  corner.** A rational B-spline with positive weights is a convex
  combination of its control points, so the whole edge lies within
  `δ = max |n·(Pₖ − q)|` of the plane, and `δ` can be enclosed. The
  corner already concedes the chart's rounding: `sign_on`'s "The
  corner's concession" takes `|ψ∘Φ(x₀, y)| ≤ |n|·ε`, not zero. With
  `|n|·ε + δ` in its place, the same argument concedes a meeting within
  `(ε + δ/|n|)` over the sine of the shared edge. The new part is an
  edge marked "on" with a stated `δ` rather than by membership: on main
  a corner is never read on a [`Banded`] cell. This changes what the
  corner reading concedes.
- **(B) Make the net exact at import.** Restate the meridian's control
  points so that they lie on one plane exactly. This moves stored
  geometry by ulps, and is generally not possible at an arbitrary angle
  without choosing the plane's normal from a few bits. It is a
  snapping-policy question for import.
- **(C) State the revolution.** Record a surface kind or net datum
  holding the axis, with the meridian stated in its plane. This helps
  only if the meridian is then held exactly in that plane, a
  representation change. A larger design.
- **(D) Leave it refused.** The row stays open. A spline dome off the
  quadrant axes, or moved, refuses at its meridians beside the pole.

## Closed (2026-12-13, lane banded-meridian)

Two Opus designers weighed the fork apart and agreed on one answer,
which is not Ev's call: no ratified text moves, and the reading is the
one `Banded` already makes for a second line edge.

- **The plane is chosen, not proved.** `spline_plane` builds a plane
  through three of the edge's control points as stored (their middles,
  at `Interval`), with no exact test. `planes_through` lists the edge
  and its ends as `Banded`, never by membership.
- **The corner beside the pole reads the side's value.** `sign_on`'s
  `Zero::Corner` arm takes a regular side on its edges, held to the
  band, beside a collapsed side at a vertex the plane lists (held or
  banded), where `ψ`'s value along the side over `|n|`, enclosed by the
  side's restricted net (`on_side`, `rect_net`), is decided zero at the
  band. "The corner's concession" never used an exact zero: its bound
  needs only `|ψ∘Φ(x₀, y)| ≤ |n|·z` along the regular side, and
  `Φ_x = 0` on the collapsed side. The conceded strip is the same `ε`
  over the sine.
- **The exact tier is retired.** Measured with the value reading alone,
  the dome at 0° holds every pair as before (pole-only 23 splits,
  edge-sharing 28), so membership read nothing the value misses. A
  spline's `Along` is never `whole`, so no `whole` arm read it.

Measured (local, instrumented; not committed):

| Body | Pole-only pairs | Edge-sharing pairs |
|---|---|---|
| `dome.step` | 2 hold, 23 splits | 4 hold, 28 splits |
| `dome30.step` | 2 hold, 11 splits | 4 hold, 26 to 28 splits |
| `dome.step` moved | 2 hold, 23 splits | 4 hold, 28 splits |

Every banded corner read (770 over the three bodies) went through the
restricted net, cells reaching the pole row included (`y` up to the
knot domain's top), reading `ψ` within about `3e-15` of zero against a
band of `1e-9`. The pole corner is a chart presentation (a spline face
is presented by `present_chart` alone, never posed), and the band
`sign_on` sees is the sweep's own linear band.

Pinned by the three dome rows in
`crates/step-import/tests/a_spline_walls_pole_is_read_where_its_half_bands_meet.rs`
(the 30° dome is `fixtures/spline-pole/dome30.step`, from
`generate.py`), and by
`a_banded_corner_beside_a_pole_is_signed_only_within_the_band` and
`a_spline_edge_gets_a_plane_chosen_near_its_points` in
`topo::injective`. Mutants, each red: the banded corner read with no
value read; a banded regular side not on its edges (both the unit row);
the banded corner arm removed (all three dome rows).

No import reaches `Interval`. The loft door's `Interval` spline walls
(`sweep`'s `a_wall_against_itself_at_its_collapsed_side` and the
`a_loft_computes_its_walls_in_t … at_interval` rows) now get a plane
through their nets' middles, read by value for every member; review
saw no verdict move there.

The new corner reading is not the spline's alone: under a `line_alike`
plane, a regular side on the banded second line beside a collapsed
side (a cone's apex) reads by the same bound.

