---
id: main-red-a-cones-circle-legs-row-counts-30-on-the-ci-runner-and-29-locally
kind: issue
title: a_cones_circle_legs_read_no_chart_frame_at_the_escalation counts 30 on the CI runner and 29 locally
status: open
opened: 2026-12-01
---


`topo ruled_region::ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation` (`crates/topo/src/ruled_region_rows.rs:~902`) pins `KEPT_CONE = 29`: the number of ±1e-8 edge queries a chart frame answers differently. In CI's `test (kernel)` at default ε on PR 7922's merge ref `be6ee0c8`, it counted **30** on both tries (job 142489834797, 2026-12-01). Locally, on that same merge ref, on the PR head `49f171fe` and on main `fbb76b1f`, it passes with 29. The local runs used CI's profile env (opt-level 1, line-tables-only, LTO off) and `--profile ci`.

7922 touches nothing in topo, so the count depends on the machine. Likely the CPU (libm or FMA paths) changes the answer of one borderline query, so it will show on main's CI too. The row pins an exact count of frame-sensitive answers, which is a measurement and not an invariant. Either pin it as a bound (≤ the measured count), or find the one query that differs between machines and read why. That query is the defect the onecopy item `a-cone-or-torus-leg-carries-its-charts-frame-into-a-crossing-at-the-band` describes, so it can't be fixed by a re-pin alone.

Filed by the FORMWORDS orchestrator while merging 7922.
