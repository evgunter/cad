---
id: the-bent-flat-wall-reads-one-rim-at-the-least-eps-where-1e-12-refuses
kind: issue
title: The bent flat wall reads one rim at the least eps 1.37e-12, where 1e-12 refuses TubeNotOneArc
status: open
opened: 2026-12-25
priority: P2
cost: E
---


## What

`geom-brep::all plane_nurbs_readings::the_plane_reads_the_section_its_lane_read`
(`crates/geom-brep/tests/plane_nurbs_readings.rs:185`, slow set) pins the
fixture "flat wall whose chart path bends" (`:259`, a bend of `1e-6`) to
`Refused("TubeNotOneArc")` wherever ε is under `1e-10`. On main `9553aac6b8`,
run locally, it holds at ε 1e-12 and fails at the least ε 1.37e-12, where it reads

    Decided { ends: ["rim ChartSide { fixed: V, end: High } ChartSide { fixed: V, end: Low }"], regions: 0 }

So the row turned when PR 9580 (ONEROUND, the admission floor) moved the least
ε the gate runs from 1e-12 to 1.37e-12; no kernel line moved it. Whether the
one-rim answer is right at 1.37e-12 is not read. The row is pinned red at the
least ε at main's reading (`:185`), on GREEN's
`main-red-two-slow-rows-no-row-holds-a-curved-section-and-a-near-tied-cone`.

## Fix

Read whether the bent flat wall's section is one rim at 1.37e-12. If it is,
pin that answer at the least ε (and say why 1e-12 refuses); if not, make the
plane lane refuse it there as it does at 1e-12. Then unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1.37e-12 cargo test -p geom-brep --test all -- --exact \
      plane_nurbs_readings::the_plane_reads_the_section_its_lane_read
