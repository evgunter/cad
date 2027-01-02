---
id: the-measured-cuts-of-a-spheroid-are-a-stretched-balls
kind: issue
title: The rows that measure a cut spheroid stretch a cut ball through a test door, where the cut itself builds
status: open
opened: 2027-01-02
priority: P3
cost: E
---


`crates/sweep/tests/a_cut_spheroids_body_is_measured.rs` cuts a ball and
stretches the result (`topo::test_support::stretched_along`, which puts each
edge on its carrier by `restate_on`, `crates/geom-brep/src/certify.rs`), since
no door cut a spheroid when it was written. So its bodies are measured
unvalidated. PR 11910 builds a spheroid cut by a plane at any lean, at rest.

**Done when** its three rows cut the spheroid itself, by the same planes
stretched, and ask the same volumes and areas of bodies at rest, or say why
one of them cannot; and the two doors are gone if nothing else uses them
(today nothing does).
