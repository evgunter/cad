---
id: extrude-arc-walls-are-ruled-in-n-not-w
kind: issue
title: extrude rules an arc leg's wall cylinder in the sketch normal, not in w, so an admitted tilted Vector fails untyped
status: closed
opened: 2026-10-01
closed: 2026-12-24
branch: lathe/oblique-arcs
priority: P2
cost: M
rides_with: an-extrusion-along-a-tilted-direction-refuses
---

## Closed (2026-12-24): every wall is ruled along the vector

An arc's wall is ruled along the vector as it is written, as a line's is
(`side_surface`, `crates/sweep/src/extrude.rs`), so every vector of the
table below builds
(`fillet_h6_cap_rim::every_wall_is_ruled_in_the_vector`,
`an_arc_extrudes_along_any_lean::a_slight_lean_builds_and_keeps_its_smooth_joints`).
The rest is `an-extrusion-along-a-tilted-direction-refuses`, closed with it.



## Finding

Found by BAND's cap-rim smooth-arm unit while writing the row that pins
which wall kinds can carry the admitted tilt.

`extrude`'s `Extrusion::Vector` door admits a `w` whose in-plane
component the `extrusion_obliquity` gate reads `Zero` (up to ε), and
then builds the walls inconsistently with it
(`crates/sweep/src/extrude.rs`, `side_surface`):

- a LINE leg's wall is `newell_plane` over the quad
  `qs[j] + w, qs[j], qs[j+1], qs[j+1] + w` — ruled in `w`;
- an ARC leg's wall is a cylinder with `axis: turn_axis(turn, normal)`
  — ruled in the sketch normal `n`, not in `w`.

The top rim arc is minted at `top_place = translation(w) ∘ place`, so it
sits off the axis-`n` cylinder by the in-plane component of `w`. At the
largest admitted in-plane component that offset is ε, and an obround
(`fillet_h6_cap_rim`'s `obround_loop`) under it does not build. Measured
on the witness tolerance (ε = 1e-9, K = 10):

| `w` | result |
| --- | --- |
| `(ε, 0, 1)` | `Op { Certification { Escalated { check: Surface2Residual, .. } } }` |
| `(ε, 0, 1e-3)` | same |
| `(ε, 0, K·ε)` and `(ε/2, 0, K·ε)` | `Op { Certification { ResidualExceeded { check: ChartResidual } } }` |
| `(0, ε, K·ε)` … `(0, ε, 1e-3)` | `SliverJoin` under `dihedral_wedge` at the tangent line–arc strut (the plane wall leans by the tilt, the cylinder does not) |
| `(0, ε/2, 1e-3)` | `Op { Certification { ResidualExceeded { check: TangentParallel } } }` |
| `(ε/2, 0, 1)`, `(ε/2, 0, 1e-3)`, `(0, ε/2, 1)` | builds |

So an input both direction gates admit refuses as an untyped
certification error from deep in `mef`, rather than either building or
refusing typed at the door. An all-line profile under the same `w`
builds (`every_extruded_cap_rim_is_transverse`'s "worst admitted tilt"
row), so it is the arc leg's ruling that disagrees.

## Shape of a fix (not decided)

Either rule the cylinder in `w` (its axis is then not the sketch normal,
and every consumer that assumes `axis = ±n` — the cap-rim smooth arm's
reachability argument among them — moves with it), or project `w` onto
`n` once the obliquity gate has read the in-plane component `Zero`, so
every wall and both caps are built from one direction. The second makes
line walls perpendicular to the caps as well — the cap-rim `Smooth` arm
in `upgrade_rim` would then be unreachable at every K, and
`fillet_h6_cap_rim::only_line_walls_carry_the_admitted_tilt` (whose
tilted-plane count would drop to 0) and the crossover row would report
it.

- 2026-11-14 — **The line leg's spelling moved, not its geometry** (BOXFINISH `boxfinish/sweep-frames`): a line wall is no longer `newell_plane` over the quad but the plane through the segment's start vertex whose normal was spelled inline in `extrude::side_surface`'s line arm — on the `Vector` course `(d × ŵ)/‖d × ŵ‖`, `d` the frame turning the segment's sketch direction and `ŵ` the vector's direction decided once — so it is still ruled in `w`. The arc leg is untouched: `turn_axis(turn, normal)`.
- 2026-12-20 — **The line leg's spelling moved again, not its geometry** (BOXFINISH `boxfinish/boxed-vector-walls`): the `Vector` arm now records the vector as its rise along the signed sketch normal and its `lean`, the in-plane part per unit of rise, and a line wall is the depth arm's sketch-turned frame spun about the segment's direction toward `(1, lean · w)`, so it still holds `w` (ruled in `w`) and is exact where the lean is zero. The arc leg is untouched: `turn_axis(turn, normal)`.

- 2026-12-23 — moved from STRUT to LATHE by `git mv` when STRUT closed (`docs/doc-ledger/strut-leaves-the-tracker.md`), id and body unchanged.

**2026-12-24 (tracker clean-up):** Still so: `fillet_h6_cap_rim::only_line_walls_carry_the_admitted_tilt` pins an arc leg's cylinder ruled in the sketch normal under a leaning vector. It is the in-band end of `an-extrusion-along-a-tilted-direction-refuses` (P0), whose open question is what wall an arc leg gets under a lean; that answer settles this row too, so take it there.
