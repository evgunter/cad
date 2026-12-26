---
id: a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing
kind: issue
title: Tier 3′ passes a body that crosses itself, and calls one that only touches itself a crossing, where a spline edge's end slope is off its true direction
status: closed
opened: 2026-12-24
closed: 2026-12-25
branch: censusread/edge-direction-error
priority: P0
cost: M
---

**P0 (2026-12-24): a whole body that crosses itself passes tier 3′**, on code
that is main's for this reading. See "A body that passes" below. The false
`Crossing` that this row was filed for is the same defect the other way round.

Found on the at-rest gate by its speed lane and traced by EMBEDGATE,
2026-12-24, on plain main `21523eaf21`, default ε. A wrong verdict, not a
refusal: a valid body is told that its boundary crosses itself.

## The body

`topo::subtract(K, rod)`, the first run of
`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`'s
`a_rod_crossing_a_cones_side_builds_in_every_order` (`rod_pose(0.0, None)`):
a cone with apex (0, 2, 0), base radius 1 at y = 0, less a rod of radius 0.2
along z, tangent to the cone's side from inside at (0.5, 1, 0).

- The op builds it and tier 3 passes it. `validate_pseudomanifold`, on the
  op's own records, answers `BoundaryCrossesItself` at
  (0.5, 1.0, −5e-17).
- **It only touches itself there.** Beside the point the rod falls away along
  the cone's generator (radius 0.2) and the cone falls away along z (0.56), so
  what is left is two slivers, one each way along the generator, that meet at
  the point alone.
- **The op did its part.** The two vertices, `8v1` and `9v1`, are on one point
  key, `5v1`, which states the tie, so no record is owed. Each vertex ends the
  two curves of one sliver.

## What decides it

`crates/topo/src/link.rs` and `link/second_order.rs`, lines as on `21523eaf21`.
The link has four sectors and no horn: a rod sheet and a cone sheet on each
sliver's wedge, bounded by the same two edges.

The four edges are spline sections. Their departures leave the point
**4.37e-6 to 4.38e-6 rad off the plane both sheets are tangent to**. At their
arms (0.570 and 0.707) that is 2.5e-6 and 3.1e-6, where the band escalates to
1e-8. The two sheets' normals agree to 1e-16. So every ray reads decidedly
off every sheet's plane, its own face's too, and:

1. `rest::first_order` (`link.rs:5392`) passes each bound as "off it … the
   faces part there at every small enough scale". The bound is the two faces'
   one shared edge, which lies in both.
2. `second_order::lenses` finds no pair. `held` asks whether each wedge ends on
   the other's ray, and `on_ray` asks for the ray on the plane first, so it
   says no of two rays that are the same edge.
3. `rest::sectors_material` (the winding comparison, `link.rs:5713`) then
   compares a rod sheet with a cone sheet, reads their windings one apart, and
   returns `Crossing`.

`TangentFan`'s own premise is "directions from the apex in the face's tangent
plane". Nothing holds an edge's departure to it.

## Which way it can be wrong

Measured on links in `link/lens_rows.rs`'s frame, each edge's ray lifted off
the plane by an angle, in all 16 choices of sign, at 1e-10 to 1e-4 rad:

| | lifted 1e-10 | 1e-9 to 3e-9 | 1e-8 to 1e-4 |
|---|---|---|---|
| four touches (two voids, two slivers, a void in material, a sliver outside it) | rests | in band | **`Crossing`** |
| four crossings (a void beside a sliver, a plane through a lens, a void outside material, a sliver in it) | refused or `Crossing` | in band | `Crossing` |

- **With a pair of sheets on one wedge** the branch says `Crossing` whatever
  else is there, so there it hides no crossing.

**A small angle hides one.** A solid corner stands with its apex on a flat
face, and one of its edges leaves the apex at a small angle to the face. The
reading (`rest::one_material_tangent`) is given that edge's direction 4.4e-6
rad off its true one, the size of `cone ∖ rod`'s:

| the edge's true angle | exact direction | off by +4.4e-6 | off by −4.4e-6 |
|---|---|---|---|
| 1e-7 to 4e-6 above the face (a touch) | rests | rests | **`Crossing`** |
| 1e-5 and 1e-4 above it (a touch) | rests | rests | **`Crossing`** |
| 1e-7 to 2e-6 below it (a crossing) | `Crossing` | **rests** | `Crossing` |
| 4e-6 to 1e-4 below it (a crossing) | `Crossing` | `Crossing` | `Crossing` |

- At 2e-6 rad and an arm of 1 m, the crossing that rests is 2e-6 m deep, 200
  times where the band escalates.
- These are links. The next section has the body.
- Measured on PR 10301's head, whose `first_order` and `sectors_material` are
  main's.

## A body that passes

One solid, one shell: the block [−1, 1]² × [0, 1] with a blind pocket from its
top. The pocket's floor is a V whose keel is one edge from (−0.25, 0, 0) to
(0.25, 0, 0). Both ends are tied to the block's bottom face by vertex–face
records. Between them the keel sags below z = 0, so the pocket breaks out
through the bottom. The two floors are cylinders of radius 1.8e5 m (at 2e-6
rad) that cross the bottom at 45°. The keel is a cubic spline whose end slopes
are off by a stated angle over its first and last 5e-4 m. The kernel certifies
it, so it lies within ε of both floors.

`validate_pseudomanifold` at the default ε:

| the keel's true angle at its ends | depth outside | end slope off by | the reading at both ends | tier 3′ |
|---|---|---|---|---|
| 2e-6, sagging | 2.5e-7 m | nothing, or −4.4e-6 | `Crossing` | refuses |
| 2e-6, sagging | 2.5e-7 m | +4.4e-6, +1e-5 | rests | **`Ok(())`** |
| 1e-6, sagging | 1.25e-7 m | +4.4e-6 | rests | **`Ok(())`** |
| 5e-6, sagging | 6.25e-7 m | +4.4e-6 | `Crossing` | refuses |
| 5e-6, sagging | 6.25e-7 m | +1e-5 | in band | refuses |
| 2e-6, arching (a touch) | none | nothing, +4.4e-6, +1e-5 | rests | `Ok(())` |
| 2e-6, arching (a touch) | none | −4.4e-6 | `Crossing` | **refuses** |

- 2.5e-7 m is 250 ε, and 25 times where the band escalates.
- With exact slopes the reading is right in every case.
- **No other check sees it.** Check 10 (which side a shell stands on) is skipped
  for a solid of one shell, and no edge pierces the bottom: the floors cross it
  from one tied point to the other. The same crossing between two solids, or
  with the pocket closed into a cavity, is refused, each by one check that
  finds a vertex on the wrong side.
- **No operation is known to make this body.** It was built by hand, with Euler
  operators and a test door that re-charts the floors. `cone ∖ rod` shows that
  operations make end slopes this far off.
- Measured on PR 10301's head.

## Why any slope is certified, and what else would stop the body

The certificate bounds where a spline lies and says nothing of its slope. A
spline that leaves at an extra slope `s` and is back on its curve a length `h`
on strays `4/27·s·h` at most, so any slope up to `2.7·ε/h` is certified: 4.5
over 0.6 nm at ε = 1e-9. No bound on the slope could come from the
certificate.

`crates/topo/src/census/fitted_slope_rows.rs` holds the body, sagging and
arching, at three slopes and in two poses.

- **What else would stop the sagging one.** On the at-rest gate
  (`embedgate/gate`, `finish` at 1e-9), tier 3′ reads its two points `Rest` as
  well. The embedding question alone stops this body: it refuses the block's
  bottom `2v1` against one pocket floor `9v1` with `WitnessUnverified` ("a
  change of side the gate does not read at the body's scalar"). It refuses the
  arching pocket too
  (`work/embedgate/the-departure-arm-refuses-valid-bodies-at-the-merged-gate.md`).
- **`subtract` was not seen to build it**: 24 cuts of such a pocket at each of
  1e-9 and 1e-6 all refuse. That is this one shape of tool, and says nothing of
  another verb.

PRs 10301 and 10384 edit `link.rs` too, and neither covers this (their lane,
from the code).

## Read 2026-12-26 (nothing run)

Is the order of reading above still the code? On main today, yes, though the
lines have moved (`crates/topo/src/link.rs`, `link/second_order.rs`):

- `rest::first_order` still passes a bound at `Some(Positive | Negative)` from
  `link.cone.side`, before `place` and `kept_bound` run. No edge key is
  compared before that `continue`.
- The structure is at hand. Each `Bound` has its `edge`, and
  `Bound::kept_with` says "one edge, or two lines on one line". But `pair` in
  `second_order.rs` calls it only in `close`, after `held` has already asked
  `on_ray` of the two rays, so a shared edge whose rays read off the plane
  never gets there.
- `rest::sectors_material` reads `link.cone.side` of raw rays and pieces, and
  uses no `Bound` at all in its crossing and through-ray loops.

So the shared edge has to be known in three places: before the `side` read in
`first_order`, before `on_ray` in `held`, and in `sectors_material`, whose
sectors would need their bounds handed in from `link.faces`.

## Closed (2026-12-25)

An edge's direction at a point is its two faces', with a bound on its error, and
one ray holds it for every reading (`crates/topo/src/link/README.md`, "A spline
edge's direction" and "An edge lies on its faces").

- **The direction and its error** (`census::ground`). Two faces that cross give
  their planes' line, off by `2κρ/sin θ` at most, `ρ` from what the point is
  measured to stand off the two. Two that are tangent there (the cone and the
  rod) give the line on which the gap between them is zero to second order, off
  within their one plane by an amount that the same distances bound. No
  constant is fitted to a measured slope.
- **An edge lies on its faces by its key.** The ray is held to its face's plane
  and names its edge (`link::Dir`, `EdgeWay`). `rest::first_order`, the pairing
  in `second_order` and `rest::sectors_material` all read that ray.
- **A reading that the error could change is undecided**, zeros too.

The cone less the rod passes tier 3′ with the op's own records
(`a_cone_less_the_rod_only_touches_itself`, in the rod's file above), and the
sagging keel never does (`census::fitted_slope_rows`). The tables above are rows:
`link::lens_rows::a_lens_between_fitted_edges_is_read_as_one_between_its_curves`
and `link::tangent_rows::a_reading_the_error_could_change_is_undecided`. Two
sheets that share an edge and cross never rest
(`link::tangent_rows::two_sheets_that_share_an_edge_and_cross_never_rest`).

What still reads a spline's slope elsewhere has its own rows:
`a-declared-pairs-cone-at-a-touch-turns-on-a-splines-fitted-slope` here,
`embedgate/edge-in-corner-drops-an-edge-on-its-fitted-slope`,
`restfront/the-tie-check-calls-two-edges-apart-on-a-splines-fitted-slope`,
`splitdoor/the-crease-side-of-a-corner-is-picked-by-a-splines-fitted-slope` and
`splitdoor/a-boolean-or-split-corner-turns-on-a-splines-fitted-slope`.
