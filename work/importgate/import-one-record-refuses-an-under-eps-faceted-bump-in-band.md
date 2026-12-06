---
id: import-one-record-refuses-an-under-eps-faceted-bump-in-band
kind: issue
title: step-import's one_record refuses a faceted bump whose crest is under ε as an ambiguity in band (observation, unjudged)
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Observation from the TOPO merge-flatten probe (branch `topo/merge-flatten-probe` @ `ea9b5eefdb`, `crates/step-import/tests/merge_flatten_import_probe.rs`, `#[ignore]`d; 2026-12-06), not judged. A faceted STEP bump (concentric planar bands inside a flat ring, δ = 0.05ε per band) is refused by the import's `one_record` pass (`crates/step-import/src/one_record.rs`) as an ambiguity in band at about 1.02–1.08ε (`step_one_record`), for every crest tried from 0.45ε to 5ε. At a 0.45ε crest every face is within ε of the ring's plane, yet the plane of a gently sloped band, extended across the far side of the full flat ring, reads about 1.02ε against it. Whether that refusal is right (the file's faces do not state one plane to ε over the group's extent) or an over-refusal (the merged face would lie within ε of every input point) is this row's question; it may follow the TOPO glued-class fork (`work/topo/a-merge-flattens-interior-vertices-it-never-re-reads.md`).
