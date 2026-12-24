---
id: rows-construct-bands-below-the-admission-floor-directly
kind: issue
title: test rows construct Band::new at ε no run admits (below eps_min), reading verdicts the floor withholds
status: open
opened: 2026-12-18
---


The admission floor (`crates/geom-core/src/tolerance.rs`, `ADMISSION_FLOOR = 32·u·D`) withholds every run at ε below `eps_min(K=10)` ≈ 1.37e-12, and the CI's least ε (`.config/least-eps`) is now that value. But 83 sites in 46 files still build a `Band` below it by hand: `Band::new(1e-12, 1e-11)` (77), `Band::new(2e-13, …)` (6) and a few `1e-13`; for instance `crates/topo/src/chart_region.rs:5668`, `crates/topo/src/r1_probes.rs:433`, `crates/topo/src/r1_probes.rs:528`, and further sites in `crates/topo/src/census/pierce_rows.rs` and `crates/topo/src/chart_region_r2_probes.rs` (`grep -rn "Band::new(.*\(1e-12\|2e-13\|1e-13\)" crates`).

`Band::new` asks nothing of the floor, so these rows read verdicts at a band no admitted run can reach. Each is either a row about the band's arithmetic alone (it can stay, said so), or a row about a run's verdict (it should read its band from a `Tol` the floor admitted, e.g. `test_utils::least_eps()`). Whether `Band::new` itself should refuse below the floor is the design question underneath.

Found by the implementer of `the-admission-floor-is-a-distance-budget-at-the-box-diagonal` while counting runs admitted today below the new ε_min (item 4a): none of these is a run.
