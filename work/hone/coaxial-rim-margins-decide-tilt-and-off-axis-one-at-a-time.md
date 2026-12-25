---
id: coaxial-rim-margins-decide-tilt-and-off-axis-one-at-a-time
kind: issue
title: coaxial_margins decides a rim's tilt and its centre's off-axis distance one at a time, not their sum
status: closed
opened: 2026-10-07
priority: P2
cost: M
closed: 2026-12-23
---

## What

`topo::surface_group`'s `coaxial_margins`
(`crates/topo/src/surface_group.rs:71`) returns the rim's tilt
levered at its radius and its centre's off-axis distance as two
margins, and every reader decides them one at a time and serves a rim
when both are Zero: `WrapRims::holds` (`bool_wrap_rim`,
`surface_group.rs:96`), `is_wall_rim` (`bool_wall_iso_rim`, with a
radius row, `solid_contain.rs:1472`) and the sphere latitude
rim (`bool_sphere_iso_rim`, `solid_contain.rs:3251`).

Found by the sweep of the TANG unit that closed
`cylinder-axis-rows-decide-tilt-and-gap-one-at-a-time` (`work/tang/`),
and filed on this slate, whose ground it lands on.

## The shape of a fix

Decide the served verdict on one margin carrying both terms, as the
section classifiers' `decide_across` (`crates/geom-brep/src/intersect.rs`)
and `carrier_cyl_reach` (`crates/topo/src/boolean/carrier_eq.rs`) do:
the zero side on `|datum| + tilt·lever`, a definite side on the datum
shrunk toward zero by the tilt, the tilt row kept only to route.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P2: tilt and off-axis distance decided as two rows: margins decided one at a time, or one verdict read off two decisions: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONE (`work/hone/`) by `git mv`, id and body unchanged: whose charter is the split and boolean lane's P2 margins. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## Closed (`boxes/one-chart-window`, 2026-12-23)

`coaxial_margins` and its three readers are gone: `is_wall_rim` before
this change, `WrapRims::holds` and the sphere latitude rim with it, when
the sphere cover stopped reading the boolean's chart trim.
