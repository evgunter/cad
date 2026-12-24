---
id: props-reads-a-cone-points-slant-by-its-own-spelling
kind: issue
title: props reads a cone point's chart v (its slant) by its own spelling, beside geom's chart reading
status: closed
opened: 2026-10-24
closed: 2026-12-24
priority: P3
cost: E
---


Found by the chart-inversion sweep's second pass (`work/chart/chart-inversion-is-spelled-three-times.md`, PR 5659), shaped at the cone's `h / cos α`.

## What

D3 ("One reading per question") makes a point's chart coordinates one reading, `geom::ChartInverse::point` (`crates/geom/src/chart_point.rs`), whose cone arm reads `v = h / cos α`. `crates/geom-brep/src/props/curved.rs` spells the same coordinate inline:

- `cone_loops`' `slant` closure, `(p - apex).dot(axis) / cos_a` (near `curved.rs:1982`);
- the cone's linear-boundary levels: each generator's two ends and each rim's centre, `(… - apex).dot(axis) / cos_a` (near `curved.rs:2809`, `:2810`, `:2820`).

These are the same expression as the reading's, so the values agree today. They are still a second spelling of one reading's arm, and they would drift from it if the cone's v changes: `work/pcert/the-projected-image-inverts-chart-points-by-a-second-spelling.md` asks whether a cone point's v is `h / cos α` or its ruling foot.

## Owed

Read these levels through `geom::ChartInverse` (built once per face) at the props band, or state why a props level is a record rather than a reading. Report any moved baseline.

Moved from CONEARM to SPIRICARM on 2026-11-20, by `git mv`, when CONEARM merged into SPIRICARM: CONEARM held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one SPIRICARM carries.

## Closed (2026-12-24, tracker clean-up): merged into `a-cone-points-v-is-read-off-its-height-in-props-and-replace-face`

That open PCERT row (P2) names the same sites in
`crates/geom-brep/src/props/curved.rs` and the same fix. The premise
here that "the values agree" no longer holds: the chart's reading is the
foot on the generator now, which agrees with `h / cos α` on the cone
only.
