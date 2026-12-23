---
id: python-evaluation-has-no-boundary-corners-twin
kind: issue
title: Python cannot ask for the ends of the edges round a named face (select::boundary_corners has no Evaluation method)
status: open
priority: P3
cost: E
refs: [9796]
opened: 2026-12-23
---

## What

`pncad::select::boundary_corners`
(`crates/editor-core/src/names/interrogate.rs:414`) answers, for a
named face or edge, each edge round it: its two ends, named and placed, and the
centre where it runs along a circle (`BoundaryEdge`). The viewer finds the
corners a frame mate can stand on with it. Python has `Evaluation.vertex_position`
for a vertex it can already name, and nothing that says which vertices are on a
face.

## What the twin would be

A method beside `face_frame` in `crates/pncad-py/src/py/value.rs`, a Python shape
for the edge it answers, a `pncad.pyi` entry, and one Python row asking a box's
face for its four corners. The census holds it as `B-BOUNDARY-CORNERS`
(`crates/pncad-py/tests/test_binding_census.py`).
