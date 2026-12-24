---
id: python-evaluation-has-no-entity-pose-twin
kind: issue
title: Python cannot ask which plane, axis or point a named entity gives (select::entity_pose has no Evaluation method)
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P3
cost: E
---

## What

`pncad::select::entity_pose` (`crates/editor-core/src/names/interrogate.rs`)
answers with the plane, axis or point a pose definition would read off
one named entity, and with `None` where the entity gives none. The
viewer draws it under a hover. Python has `Evaluation.face_frame`,
`edge_frame` and `vertex_position`, which answer a frame or a point and
not the pose a mate reads: a script cannot ask "which axis would a mate
of this face take" before writing the mate.

## What the twin would be

A method beside `face_frame` in `crates/pncad-py/src/py/value.rs` taking
the kind asked for, a Python shape for the three poses it can answer
(`pncad::document::pose::PoseValue`'s plane, axis and point), a
`pncad.pyi` entry, and one Python row asking a ring's face for its axis
and a box's face for none. The census holds it as `B-ENTITY-POSE`
(`crates/pncad-py/tests/test_binding_census.py`).

## Closed (2026-12-24, tracker clean-up): merged into `python-evaluation-has-no-edge-carrier-kind-twin`

The finding is carried in `python-evaluation-has-no-edge-carrier-kind-twin` under "Merged from"; one lane would do both.
