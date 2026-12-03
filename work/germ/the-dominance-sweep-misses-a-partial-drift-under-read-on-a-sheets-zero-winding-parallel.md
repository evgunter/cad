---
id: the-dominance-sweep-misses-a-partial-drift-under-read-on-a-sheets-zero-winding-parallel
kind: issue
title: The dominance sweep catches a partial Drift under-read on a sheet's zero-winding parallel in no draw
status: open
opened: 2026-12-03
priority: P3
cost: E
---


Filed by GERM's S3c lane (`germ/sizes-s3c`, PR 8043), from the S3c
confirming review at `5cdb62d98`.

## Measured

S3c moved `envelope_lemma_fuzz`'s `AxisCircle` draw off a near-horn lemon's
equator. That draw had `R + r = ρ` inside the band, which is no sheet. The
draw now puts the circle on a held lemon's parallel of radius `ρ` beside an
apex (`R = −r/2`, so `R + r = r/2`). The zero-winding torus-parallel arm
(`crates/geom-brep/src/pcurve_cache.rs`, `Derivation::TorusParallel` with
`beta = 0`) then adds a `Radius` term of `tube + R + r` of order `r`, which
swamps its `Drift` term.

The reviewer measured how often the dominance sweep
(`the_envelope_dominates_the_stored_images_residual_on_every_periodic_arm`)
reds an under-read, over 8 fresh seeds, the old draw against the new:

| under-read | old draw | new draw |
|---|---|---|
| `Drift` dropped | 6/8 red | 0/8 |
| `Radius` under-read | 5/8 red | 2/8 |

A thin lemon a held sheet can reach (`R + r` just past the band) restores
`Radius` to 4/8, but not `Drift`. The pinned coverage row
(`every_arm_and_term_is_load_bearing_in_a_pinned_sweep`) still reds `Drift`
dropped entirely. It does not red `Drift` under-read in part.

## Owed

A deterministic row: a held sheet near its band edge where `Drift`
dominates the arm's envelope, red when `Drift` is under-read by half.
