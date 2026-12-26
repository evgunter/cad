---
id: import-reads-two-carriers-as-one-by-its-own-distance
kind: issue
title: STEP import reads two analytic surfaces as one record by its own summed distance, beside the kernel's carrier-pair reading
status: parked
opened: 2026-12-25
priority: P1
cost: M
design: true
refs: [carrier-coincidence-is-decided-by-seven-readings]
blocked_on: [carrier-coincidence-is-decided-by-seven-readings]
---


Cut from `carrier-coincidence-is-decided-by-seven-readings` at its re-read on 2026-12-25.

`step-import/src/one_record.rs` (`gap`, `datums`, `charts_agree`) decides whether two analytic surfaces are one record by one summed distance over each face's reach, at the file's band. The kernel's pair reading (`geom_brep::carrier_eq` with `topo::boolean::carrier_pair`) is a second one. `[one-way.readings]` says that import reads the same readings with the file's coincidence distance as the band. The two differ on at least two cones with opposite axis directions, which the ladder can read as one double cone and import never links, and on the torus's bound.

Open: whether import's extent (each face against the other's record) and the kernel's (one ball round both) are to be one, which is part of the fork on a pair's extent (`carrier-coincidence-is-decided-by-seven-readings`), and whether two cones with opposite axes are one surface there.
