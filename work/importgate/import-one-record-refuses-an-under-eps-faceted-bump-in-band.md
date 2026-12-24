---
id: import-one-record-refuses-an-under-eps-faceted-bump-in-band
kind: issue
title: step-import's one_record refuses a faceted bump whose crest is under ε as an ambiguity in band (observation, unjudged)
status: closed
opened: 2026-12-06
closed: 2026-12-23
priority: P3
cost: M
pr: 10209
branch: importgate/one-record-sets
---


Observation from the TOPO merge-flatten probe (branch `topo/merge-flatten-probe` @ `ea9b5eefdb`, `crates/step-import/tests/merge_flatten_import_probe.rs`, `#[ignore]`d; 2026-12-06), not judged. A faceted STEP bump (concentric planar bands inside a flat ring, δ = 0.05ε per band) is refused by the import's `one_record` pass (`crates/step-import/src/one_record.rs`) as an ambiguity in band at about 1.02–1.08ε (`step_one_record`), for every crest tried from 0.45ε to 5ε. At a 0.45ε crest every face is within ε of the ring's plane, yet the plane of a gently sloped band, extended across the far side of the full flat ring, reads about 1.02ε against it. Whether that refusal is right (the file's faces do not state one plane to ε over the group's extent) or an over-refusal (the merged face would lie within ε of every input point) is this row's question; it may follow the TOPO glued-class fork (`work/topo/a-merge-flattens-interior-vertices-it-never-re-reads.md`).

## Closed (2026-12-23)

It was an over-refusal. Import now gathers the records into sets before it
keeps one, and an in-band pair inside a set that some record holds refuses
nothing. Measured with the probe's scenes (96-gon rings, 0.05ε a band, ε =
1e-9): the 0.45ε crest imports, its top one face and every top vertex of the
file within 0.45ε of it. Crests of 1.25, 2.45 and 5 ε still refuse, now
because no record holds the whole bump, and the refusal states the crest's
own height (1.25e-9, 2.45e-9, 5e-9 m) where it stated about 1.02 to 1.08 ε
for all of them. `a_faceted_bump_joins_whole_under_eps_and_refuses_past_it`
(`crates/step-import/tests/one_record_forms_its_sets_first.rs`) pins the
0.45 ε and the 1.25 ε crest on a square bump.
