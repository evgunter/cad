---
id: a-root-three-isolations-share-is-met-past-a-disjoint-pair
kind: issue
title: One root three isolations share is met in turn, so a disjoint pair is passed over in a release build
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Filed by the `sectarms/spline-node-at-rest-osculating` lane (PR 9826),
found by reading, not by a failing run.

`ssi::one_arc::distinct` (`crates/geom-brep/src/ssi/one_arc.rs`) groups
isolations of one root and folds each group's boxes with
`Box3::meet_sound`. `Certification::meet_sound` answers the certified
side where the other is refused, and a disjoint pair is an assertion in
a debug build and a refused enclosure in a release one. Groups join
through a common member, so a group can hold two disjoint boxes: their
refused meet is then replaced by the third box, and the contradiction
between two proofs is not seen. `ssi::enclose::meet_readings` folds the
certified readings with `Certification::meet` instead, which keeps the
refusal.

## Done when

A group holding a disjoint pair refuses in a release build, with a row.
