---
id: a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing
kind: issue
title: Tier 3′ leaves a solid that only touches itself undecided where its spline edges run between faces that share a tangent plane (cone less rod)
status: open
opened: 2026-12-24
priority: P1
cost: M
---

**It was P0 (2026-12-24)**: a whole body that crosses itself passed tier 3′. That
is fixed, with the false `Crossing` between faces that cross. What is left is a
valid body refused as undecided: "What is left" below.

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

## What is fixed

A spline edge's direction is read off its two faces, with a bound on its error,
and every reading charges that error, a zero's included
(`crates/topo/src/link/README.md`, "A spline edge's direction"). The sagging
pocket is a crossing and the arching one passes, whatever the slope.

## What is left

The body at the top, the cone less the rod, is a touch of faces that share a
tangent plane, and those do not say which way their edge runs. It was called a
crossing and is now undecided. To pass, its edges' direction and bend have to
come from the two faces' second order, and its shared edges have to be taken as
lying on both faces by structure.

## Done when

- The body at the top passes tier 3′.
- A shared edge is taken as lying on both its faces because it is their edge,
  not because its ray reads there. Changing `first_order` alone is not enough:
  the lens pairing and `sectors_material` read the same rays.
- Two sheets that share an edge and do cross still do not rest
  (`link::tangent_rows::two_sheets_that_share_an_edge_and_cross_never_rest`).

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
