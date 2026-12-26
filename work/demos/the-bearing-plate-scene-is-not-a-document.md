---
id: the-bearing-plate-scene-is-not-a-document
kind: issue
title: The bearing plate scene works on kernel bodies, though a document can hold the bracket it fits
status: open
opened: 2026-12-26
priority: P3
cost: M
refs: [no-scene-models-on-an-imported-part, two-bodies-outside-a-document-have-no-clearance-door]
---

Filed by the import node (`work/export/a-document-cannot-hold-an-imported-body.md`).

`demos/tour/src/bearingplate.rs` was made when no document could hold an
imported body, so it works on the kernel's bodies. It finds the bracket's
flange by its shape (`Flange::read`), asks its clearance of the engine's
sweep, and copies its sizes out of the bracket as numbers. `Node::Import`
now holds the bracket, its faces have names, and a boolean takes it
(`TestBearingplate` in `crates/pncad-py/tests/test_north_star.py` drills it
in a document).

**Done when** the scene is one document: the bracket imported, the plate's
sizes measured off its named faces, the dowels drilled through both, and the
gap at the spigot a clearance assertion. The stop's row in
`docs/guide/north-star-audit.md` is then an outright YES once a Python test
builds the same.
