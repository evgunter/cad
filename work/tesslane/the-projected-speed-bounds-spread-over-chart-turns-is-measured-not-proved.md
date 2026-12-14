---
id: the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved
kind: issue
title: the projected-speed bound's spread over chart turns is measured, not proved
status: open
opened: 2026-12-05
priority: P3
cost: M
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033).

## What

`geom_brep`'s `pcurve_cache::speed::part_stretches` halves a part of a
projected net while its upper bound on `ρ` (on a torus, its meridian box's
far corner from the core circle) stands more than twice above its lever,
to a depth of 20, and reads the lever off the part's restricted controls
(`hull_levers`). How loose the bound reads then no longer follows how the
chart frame is turned about its axis, or where an arc sits round a torus's
tube. That is measured. It is not proved.

What an argument has: on a part short of the depth the lever is within
twice the part's true distance, and the speed charged to a part is its
knot span's however the span is cut, so two cuts of one span read within
2 of each other. What it lacks: a part at the depth; the hull lever's
directions, which are two and chosen at `f64`; and the image's own piece
breaks, which the mint places by the frame.

## Measured (PR 8033; conic arcs minted through `chart_pcurve`, each at 24 turns or placings, 300 seeds)

Largest bound over least, per arc, at a depth of 20:

| family | arcs | worst |
|---|---|---|
| unit sphere, small circles, azimuth; least distance `d` from the pole axis in `[1e-5, 1e-4)` | 2 | 1.214 |
| `[1e-4, 1e-3)` | 54 | 1.275 |
| `[1e-3, 1e-2)` | 538 | 1.260 |
| `[1e-2, 3e-2)` | 1,213 | 1.265 |
| `[3e-2, 0.1)` | 4,320 | 1.272 |
| `[0.1, 0.3)` | 12,595 | 1.318 |
| `[0.3, 1]` | 41,278 | 1.381 |
| unit cylinder, plane sections, azimuth | 60,000 | 1.306 |
| torus (major 1, minor 0.05 to 0.6), meridian arcs, tube angle | 180,000 | 1.497 |
| cone (half angle 0.15 to 1.1), tilted plane sections `1e-4` to 1 above the apex, azimuth | 60,000 | 1.335 |

By depth, on 60 of those seeds (sphere bands `d < 1e-3`, `1e-3..1e-2`,
`1e-2..3e-2`, `d ≥ 3e-2`; then the cylinder):

| depth | | | | | |
|---|---|---|---|---|---|
| 6 | 1.338 | 3.788 | 1.384 | 1.332 | 1.304 |
| 12, 20, 30, 40 | 1.198 | 1.251 | 1.255 | 1.332 | 1.304 |

At a depth of 6 over all 300 seeds the sphere's bands `[1e-4, 1e-3)`,
`[1e-3, 1e-2)` and `[1e-2, 3e-2)` read 106, 182.8 and 1.797: an arc
passing 0.0018 from a pole read 827.7 at one turn and 1422.1 at another
(`speed_net_rows::an_arc_two_thousandths_from_a_pole_reads_alike_at_every_turn`
pins it).

Nothing in any family reads under the image's sampled speed.

## What a fix owes

A statement of the spread with its premises, or a counterexample: an arc
whose bound at two turns differs by more than the halving factor with no
part at the depth.

