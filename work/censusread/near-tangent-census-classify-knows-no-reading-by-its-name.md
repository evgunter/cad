---
id: near-tangent-census-classify-knows-no-reading-by-its-name
kind: issue
title: near_tangent_census_classify.py matches no finding by name, and models an edge pair's old readings
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the reviews of PR 11045.

`scripts/oracles/near_tangent_census_classify.py` re-reads the margins that the
census escalates on and matches each to a finding by name and value. Its
`FINDING` pattern asks for `esc pm_census_<name>`. The probe that feeds it
(`crates/sweep/examples/near_tangent_census_probe.rs`, `finding`) prints
`Predicate`s, which are now spelled `topo::CensusRead::<Name>`. So by reading it
matches no escalation of any kind and files no error; it was not run.

Its `ee_readings` are out of date besides: `ee_span` is the four reaches along
the edges to the lines' closest point and `ee_gap` the lines' distance there.
The census reads neither. It reads each end's distance from the other's line
(`EdgesSpan`), each edge's least distance from it (`EdgesGap`), and how far one
lies past the other (`EdgesBeside`), in `census.rs` `crossing_run`. A definite
`EdgeEdgeCross` is classed by `ee_span` too.

**Fix:** name the readings as the census does, in every kind; re-pose the edge
pair's three; and refuse where a finding named by the census matches no reading.
