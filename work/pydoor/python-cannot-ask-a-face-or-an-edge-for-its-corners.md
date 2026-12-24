---
id: python-cannot-ask-a-face-or-an-edge-for-its-corners
kind: issue
title: Python cannot ask a face or an edge for its corners
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: E
---

## What

`pncad::select::boundary_corners` (`editor_core::names::interrogate`)
hands back the boundary of the face or the edge a caller holds by name,
edge by edge: each edge's two ends, by name, with their positions, and
the centre of the circle an edge runs along (`BoundaryEdge`). The viewer
reads a mated face's corners with it (`crates/viewer/src/one_mate.rs`).

Python has no spelling for it. `Evaluation.all_vertices` lists every
vertex of a body and `Evaluation.vertex_position` places one, so a
caller can find where all the corners are, but not which of them bound
the face it selected.

## What the door would be

A method beside `Evaluation.vertex_position`
(`crates/pncad-py/src/py/value.rs`), with the same refusals, a Python
shape for a row, a `pncad.pyi` entry, and one Python row reading a box
face's four corners and a round edge's centre. The Rust door leaves out
an edge with an end that has no name of its own; the Python docstring
says so too.

The binding census carries the debt meanwhile, as `gap:` entries under
the family `B-BOUNDARY-CORNERS` in
`crates/pncad-py/tests/test_binding_census.py`. Closing this row takes
both entries and the charter off the roster.

## Closed (2026-12-24, tracker clean-up): merged into `python-evaluation-has-no-edge-carrier-kind-twin`

The finding is carried in `python-evaluation-has-no-edge-carrier-kind-twin` under "Merged from"; one lane would do both.
