---
id: main-red-the-spinning-top-lands-248-of-272-apex-planes-at-1e-12
kind: issue
title: main red at 1e-12: review_5956_r1_probes' spinning top lands 248 of 272 apex planes, under its 97% floor
status: open
opened: 2026-12-18
priority: P2
cost: C
---


Found by the SECTCONE lane `sectcone/join-apex-node` (PR 9560), probing
its branch at `CAD_TOLERANCE_EPS=1e-12`, slow set, and then main.

`sweep::all review_5956_r1_probes::r1_a_cone_on_a_cylinder` (the
spinning top: a cone standing on a cylinder, apex on top, cut by the
planes through its apex) is red at 1e-12 on main `d990453b51` (run
50187447449). It lands 248 of 272 planes, against the row's measured
floor of 97% (`review_5956_r1_probes.rs` `report`, the
`landed * 100 >= posed * 97` assertion). The 24 refusals are 20
`Join(SectionUnresolved)` and 4 `Reduce(ApexSection)`; no landed side is
wrong. PR 9560's branch gives the identical tally (run 50178240176); its
change reaches no plane split.

The row's own comment ("every solid here lands at least 268 of its 272
planes (98.5%) at ε 1e-6, 1e-9 and 1e-12") no longer holds of this solid
at 1e-12.

The row runs at 1e-12 only on the nightly's loop and on a PR that edits
its file. No open item names this stop: EMBEDCONE's apex census
(`the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex`)
lists the row among its refusing rows at the default ε, by its cells,
not this floor at 1e-12.

## Done when

The row is green at 1e-12 on main, by the refusals landing or by a
floor re-measured at 1e-12 with its reason stated in the row.
