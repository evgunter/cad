---
id: a-revolved-spline-walls-pole-may-read-as-a-loose-vertex-in-the-departure-arm
kind: issue
title: A revolved spline wall that reaches the axis has a chart that collapses at its pole with no null edge, and the departure arm reads a collapsed side only on a cone or a sphere, so its polar cells may split without end
status: closed
opened: 2026-11-12
closed: 2026-12-10
priority: P2
cost: E
pr: 8893
branch: embedsmooth/spline-pole
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate, two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there]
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

