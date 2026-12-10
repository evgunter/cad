---
id: a-revolved-spline-walls-pole-may-read-as-a-loose-vertex-in-the-departure-arm
kind: issue
title: A revolved spline wall that reaches the axis has a chart that collapses at its pole with no null edge, and the departure arm reads a collapsed side only on a cone or a sphere, so its polar cells may split without end
<<<<<<< HEAD
status: dispatched
=======
status: closed
>>>>>>> origin/main
opened: 2026-11-12
closed: 2026-12-10
priority: P2
cost: E
<<<<<<< HEAD
branch: embedsmooth/spline-pole
=======
pr: 8893
branch: embedsmooth/spline-pole
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate, two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there]
>>>>>>> origin/main
---


## Finding

From CLEAR's lane clear-pairs, the sweep behind
`the-certificate-runs-out-of-pairs-on-eight-finished-tour-bodies`.
That lane taught `present_chart` (`crates/topo/src/injective.rs`) to
read a sphere's pole as a collapsed side of its chart, as it already
read a cone's apex. A cell holding the pole is near both seam
meridians and the pole; read as a loose vertex, the pole left every
polar strip of one half-band against every one of the other to split
until the walk ran out of pairs.

The sweep's hit list, chart collapses that carry no null edge:
- a cone's apex: read (`nappe`, the apex arm);
- a sphere's pole: read since that lane;
- a full revolve's pole on a SPLINE wall (a profile segment that is
  not a line or an arc, ending on the axis): `revolve` mints one pole
  vertex where every meridian chain meets (`Revolved::poles`,
  `crates/sweep/src/revolve/mod.rs`) and no null edge, and the
  wall's chart collapses there. Not read, and not measured: no tour
  body that runs out of pairs has one, and no fixture was built.
- a torus has no collapse while it is a ring; a spindle sheet is
  refused by kind.

## What a fix needs

First a fixture: a full revolve of a profile whose spline segment
ends on the axis, split into half-bands, asked the injectivity
question. If its polar cells split without end, read the pole as the
sphere's is read: the chart line where the wall's radius vanishes, a
collapsed side whose vertex is decided at the pole.

## 2026-12-10: confirmed and fixed (EMBEDSMOOTH lane spline-pole)

**`revolve` cannot mint the wall the finding names.** A profile segment
is a line or an arc (`profile::Segment`), and every wall `revolve`
places is analytic (`sweep::revolve::surfaces::wall_surface`). The
built route to a spline wall that reaches the axis is import. The
fixture is `crates/step-import/tests/fixtures/spline-pole/dome.step`
(`generate.py` beside it). It is a full revolution of a cubic profile
`(1, 0) → (0, 1)` that is level at the axis, stated as two rational
B-spline half-bands. Each band's `v`-high row is the pole, one stored
point, and the file states no edge there. The file imports as four
spline quarters: each half-band is split at its double knot. Tier 3
passes it and places the pole (check 6).

**The finding is real, and the body's own question hides it.** The
whole dome refuses `CollapsedChart` at a quarter against itself at the
pole, in 323 splits. That refusal is `certify_self`, EMBED's open row
`a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`.
The departure arm's reading shows once each pair of quarters is asked as
two scopes (65,536 pairs, hosted probe):

| pair | main | with the fix |
|---|---|---|
| two quarters sharing only the pole (2 pairs) | `Budget(Pairs)`, 37 s each | `Holds`, 23 splits |
| two quarters sharing a meridian or knot line (4 pairs) | `Budget(Pairs)`, 89-113 s each | `Uncertified { Edge, Departure }`, 209 splits |

**The fix** (`crates/topo/src/injective.rs`) generalises the
collapsed-side reading from a cone's or sphere's latitude to a side on
either chart axis. `singular_ends` returns `(side, line, point)` and
gains a spline arm: each collapsed side of the net
(`chart_singularity::collapsed_sides`) that the vertex is at, at its
knot domain's bound. `present_chart_in` and
`reaching_its_singular_points` read the side's axis. The finding asked
for the reading on any surface of revolution whose profile meets the
axis. The test is the net's, not the revolution's: a boundary iso whose
control row is one stored point is exactly that point (positive
weights, clamped), so `Φ_along` vanishes on it. That is the only
property `sign_on`'s corner bound and the side reading rest on, and it
holds for a loft's pinned corner as much as for a revolution.

**Rows**:
- `topo` `injective::presentation_rows::a_spline_charts_collapsed_side_is_a_collapsed_side_of_its_face`
  pins a bilinear net collapsed on `v` and on `u`.
- `step-import::all` `a_spline_walls_pole_is_read_where_its_half_bands_meet::a_spline_domes_quarters_part_at_their_pole`
  pins the dome's six pairs.

Mutation-checked on hosted probes: with no spline arm, both rows go
red. With the spline arm read on `v` only, the unit row goes red on
`u`.

**Left**: the edge-sharing pairs' refusal is a tangent edge between two
spline walls, filed as
`two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`
(P2). The dome is Embedded only once both that row and EMBED's
self-pair row land.


## 2026-12-10: the dual review's fixes (EMBEDSMOOTH lane spline-pole)

Both reviewers found that `parallel_at` was documented as answering
for a whole parallel from one point. That holds on a sphere or a cone,
but not on a net, and the PR called it on spline faces. Changes:
- **A net's strip is not read off one point.** On a spline chart,
  `reaching_its_singular_points` asks the face's stored extent to reach
  the knot bound itself, and refuses a face whose end stops short
  (`Structural`). `ends_on_collapse` runs an edge on to a net's
  collapsed side only where the edge's end reaches the side's line. The
  sphere's and cone's strip arguments now say why they hold: distance
  to the pole or apex falls towards it, parallel by parallel. Widening
  a known extent is a superset and needs no premise. Running an edge
  on is the step that does, and that is what is guarded.
- **One real point.** `spline_ends` reads a collapsed side only where
  its point is a point interval whose coordinates each certify. A wide
  interval stored twice is one description of a set, not one point.
- **Fail loud.** The spline arm matches `Nurbs` and `Approx` by payload,
  so there is no permissive "no net" branch.
- **Style.** `Side::low` replaces the five low/high splits and the
  `side.into() > 0.0` tests. The `latitude` closure is gone. The
  "Why a collapsed side is read" comment is rewrapped.
- **Not done, now with a home.** The `Interval` measure of the
  pole-only pairs, and reading a short net strip, are lines in
  `two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`.

**Rows** (`topo` `injective::presentation_rows`):
- `a_spline_charts_collapsed_side_is_a_collapsed_side_of_its_face` now
  covers all four sides, over `[0, 1]` and over `[2, 5]`, and asserts
  the bound read.
- `a_spline_vertex_is_at_its_own_collapsed_side_alone`: a net with two
  collapsed sides at different points.
- `a_spline_vertex_at_no_one_collapsed_side_refuses`: two sides at one
  point, a wide point stored twice, and an uncertified knot bound.
- `a_spline_face_short_of_its_collapsed_side_is_not_run_on`: a known
  extent short of the side refuses. With no extent, an inside fan's
  edges are run on where they reach the side and not where they stop
  1e-12 short.

The endpoint census for `injective.rs` is re-pinned at (346, 123): six new reads, less two that main's `shared_part` (PR 8840) took out.
The new reads are `spline_ends`' point test and `ends_on_collapse`'s
reach, both behind asks.
