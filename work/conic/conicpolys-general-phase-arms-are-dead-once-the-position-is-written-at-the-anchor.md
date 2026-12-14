---
id: conicpolys-general-phase-arms-are-dead-once-the-position-is-written-at-the-anchor
kind: issue
title: ConicPoly's general-phase arms are unreached once every position is written at (1, 0) about its anchor
status: open
opened: 2026-12-14
priority: P3
cost: C
---


Filed by `conic/anchor` (PR 9159), from both reviews (r1 Q7).

Every `ConicPoly` a `Position` builds is written in the form
`Held::Centre` or `Held::Arc { phase: (1, 0) }`
(`crates/geom/src/curves/conic/polynomial.rs`, `Position::form`): a
position about an anchor at any phase turns its pair by the anchor's
anomaly first (`Turn::back`). So the polynomial's arms that take any
phase, `anchored_roots`, `offset_crests`, `offset_extent`,
`split_second`'s fold, `harmonics`, `half_angle_about` and `turn_sups`
(and `anomaly_offsets`, the anomaly form their variable is read in),
are reached only at `(1, 0)` outside the polynomial's own rows, which
build general-phase polynomials directly.

## What is owed

Once `conic/polynomial` and `conic/anchor` have both landed, strip the
general-phase arms to `(1, 0)` (or to the anchor form alone), with the
rows that build them directly.

**The formation magnitudes have no production reader (2026-12-14, PR 9159
triage).** `ConicPoly`'s `mag` is read only by `ConicPoly::terms` and by
`split_second`'s copy of it into `first`. `terms()` has no caller in
production; its one reader is `curves::conic::phase_rows`. So
`Turn::magnitudes` is unobservable outside rows: replacing its phase arm
with `(mx, my)` survives geom's rows and the whole downstream fast set
(`cargo nextest run --profile ci -p geom-brep -p topo -p sweep`, 11017 of
11017). Strip `mag` with the arms, or give `terms()` the reader it was
written for.
