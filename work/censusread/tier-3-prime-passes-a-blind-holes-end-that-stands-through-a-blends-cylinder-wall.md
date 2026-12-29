---
id: tier-3-prime-passes-a-blind-holes-end-that-stands-through-a-blends-cylinder-wall
kind: issue
title: validate_pseudomanifold passes a body whose blind hole's end stands outside it, its edges through a cylinder wall
status: parked
blocked_on: [the-at-rest-gate-certifies-embedding]
opened: 2026-12-26
priority: P0
cost: M
---

Found by the last review of PR 11308 (BAND). A body with four straight edges
through one of its own cylinder walls, and material where there is none,
passes `validate_geometric` and `validate_pseudomanifold`.

## The scene

A plate one high on the outline (x, y; bulge)
`(0,0;0) (1.8,0;0) (2,0.2;0) (2,2;0.5) (0,2;0)`, a blind hole 0.002 across
from below at (1.97, 0.45), and the whole top rim blended at 0.08. On main
before PR 11308 the blend's reach did not see the hole, and built over it:

| Blend | The hole's end | `validate_pseudomanifold` |
|---|---|---|
| chamfer (a plane band) | 0.01 under the top | refuses: "an edge passing through a face … is an unrecorded contact" |
| fillet (a cylinder band) | 0.002 under the top | **`Ok`**, though the end stands 0.033 outside the body |

Over the review's scenes about half of such bodies pass. The two scenes that
the review had kept back pass as well.

PR 11308 makes the blend refuse all of these, so to have the body again,
build at `534930f8b2b`, or make it by hand: a plate with a rounded edge and a
square hole's end through the round. The probes are in
`analysis/review/round-corner-reach/` at `b43eec3f4e0`
(PR 11308's review branch; `run.py`, `genb.py`).

## Traced (2026-12-26, `censusread/pierced-round-wall`, main `0eb957ea38a`)

**The pair is never asked.** No box, tie, kept fact, wall trim or undecided
reading is involved. Of the census's passes (`crates/topo/src/census.rs`):

- `sweep_edge_face`, the pierce's pass, runs over `Geo::faces`, and
  `snapshot` puts plane faces alone there. A curved face goes to
  `Geo::curved_faces`.
- `sweep_edge_in_curved_face` takes a straight edge against a curved face of
  its own solid, only to find one that lies *in* the face. An edge that is
  decided off the carrier is `Clear` at once (`pair_edge_in_curved_face`).
- `sweep_cross_solid_backstop`, which refuses an unread curved pair, returns
  at once for a body of one solid.

With the box filter off (`CensusStrategy::Idealized`) the traced sweeps read
227 edge and face pairs on the scene, and none names the cylinder's face. The
module docs say so: "Genuinely undetected until C9/C6: the other SAME-solid
distinct-key curved pairs". It is as old as the census in this checkout, whose
history is cut at 2026-12-19.

**It is ruled whose question this is.** Within one solid the embedding
question is the one search for a meeting that no tie states, and the census's
discovery sweeps stop reading pairs of one solid (Ev, PR 9621;
`docs/DESIGN.md` `[topology.tiers]`, `[topology.census]`;
`work/embed/the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell.md`).
A new sweep in the census would go against that. What is missing is the ask at
the gate, `work/embedgate/the-at-rest-gate-certifies-embedding.md`.

## How far it goes

`crates/sweep/examples/pierced_wall_probe.rs`: a blind hole from the flat
floor, its end then moved out through the wall by `topo::replace_face_offset`.
Bits 0.002 to 0.25 across, the end 0.002 to 2 over the wall. The oracle is the
wall's height over the hole's footprint. At ε 1e-9:

| The wall | bodies that cross | tier 3 `Ok` | tier 3′ `Ok` | tier 3′ refuses | sound twins, all `Ok` |
|---|---|---|---|---|---|
| plane (a chamfer) | 14 | 14 | **0** | 14 `EdgeFacePierce` | 1 |
| cylinder, convex | 14 | 14 | **13** | 1 `EdgeFacePierce` | 1 |
| cylinder, concave | 12 | 12 | **12** | 0 | 2 |
| a rod's cylinder, the hole leaning | 4 | 4 | **4** | 0 | 2 |
| cone | 14 | 13 | **11** | 2 `EdgeFacePierce`, 1 `NegativeVolume` | 1 |
| sphere, convex | 14 | 14 | **14** | 0 | 1 |
| sphere, concave | 13 | 13 | **12** | 1 `EdgeFacePierce` | 1 |
| torus, convex | 14 | 13 | **12** | 1 `EdgeFacePierce`, 1 `NegativeVolume` | 1 |
| torus, concave | 12 | 11 | **11** | 1 `NegativeVolume` | 2 |
| spline (`barrel_solid`), the hole leaning | 4 | 4 | **4** | 0 | 2 |

So 93 of the 101 through a curved wall pass tier 3′. The counts are the same
at ε 1e-6 and 1.37e-12, where the spline rows were not run. Three of the
probe's poses do not build, and are in no count.

- **`finish` and tier 3 ask nothing of this kind, of a plane wall either.** A
  finish runs tier 3 and not the census. They pass every one of these bodies
  but three, whose ends are so far out that the volume is negative.
- **Where tier 3′ refuses a curved wall's body, it is by a plane face**: a wall
  edge that passes through the hole's own flat sides (over a rim, over a seam
  that is a straight edge). A hole clear of the wall's edges passes.
- Size, depth, the wall's kind, which way it bends, and a round or a square
  hole make no difference.
- Two solids are not silent: a peg through a curved wall is `CensusUndecidable`,
  and through a plane one `EdgeFacePierce`. The assembly's gate reports the
  same, but `finish` passes both.
- The body is still reachable on main: one call of `replace_face_offset`, whose
  result is construction state, and then `finish`, which answers `Ok`.

## What the embedding question says of them

`clearance::embedded`, as it stands on main, was asked of the same bodies.
Off the spline wall it answers `Crosses` on all 111 bodies of one solid that
cross, the plane's included, and on the 8 pegs, and `Embedded` on all 12 sound
twins, at each of the three ε. A sound body took at most 0.8 s and a crossing
one 0.1 to 54 s, in an unoptimised build on a loaded machine. On the spline
wall it says nothing: it answers `Crosses` on the barrel with no hole too,
which is
`work/embedwalk/a-face-across-a-closed-spline-walls-seam-is-read-as-crossing-itself.md`.

## Decided: it waits for the gate (orchestrator, 2026-12-26)

The gate asks the one question that finds these bodies, at the door that every
operation goes through (`work/embedgate/the-at-rest-gate-certifies-embedding.md`,
P0, in flight). When it lands, the bodies of `pierced_wall_probe.rs` become
pinned rows and this row closes.

No interim door is built. `validate_pseudomanifold` could ask the question first
and refuse on `Crosses`, but no operation calls it: outside tests a search shows
the Python `validate_pseudomanifold` alone, and an assembly's gate reaches the
census by another path. So `finish` would pass these bodies still, while the
closed spline walls, where `Crosses` is false, and the solids that touch
themselves on record, which the question is handed no records for, would be
refused.
