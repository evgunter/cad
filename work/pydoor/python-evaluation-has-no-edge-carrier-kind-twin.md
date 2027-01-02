---
id: python-evaluation-has-no-edge-carrier-kind-twin
kind: issue
title: "Four named-entity reads that Rust has are unbound on Python's Evaluation: edge_carrier_kind, entity_pose, boundary_corners and faces_share_area"
status: open
opened: 2026-09-14
priority: P3
cost: M
---


## What

`Evaluation.face_carrier_kind` (`crates/pncad-py/src/py/value.rs`,
beside `face_frame`/`edge_frame`/`vertex_position`) hands a Python
caller a named face's stored `SurfaceKind` tag. As of TOPO's
`edge-carrier-kind-has-no-readback-door` the edge side has the same
read at every Rust layer — `topo::readback::edge_carrier_kind`, the
`query::edge_carrier_kind` flattening, the document twin
`editor_core::names::interrogate::edge_carrier_kind`, and the
`pncad::select` / `pncad::prelude` re-exports — and the chain stops at
the binding: Python can ask an edge for its FRAME (`edge_frame`) but
not for its KIND, so "is this edge straight" has no Python spelling
while "is this face planar" does.

## What the twin would be

One method beside `face_carrier_kind`, the same four lines:

```rust
fn edge_carrier_kind(&self, py, node: &NodeId, name: &str) -> PyResult<CurveKind> {
    let name = super::doc::name_from_text(name)?;
    pncad::select::edge_carrier_kind(&self.inner, node.0, &name)
        .map(super::select::curve_kind)
        .map_err(|err| super::readback::readback_err(py, &err))
}
```

The Python-side `CurveKind` mirror and its `to_kernel` already exist
(`crates/pncad-py/src/py/select.rs`, the selector's `CurveKinds`
comparand), so what is missing is the kernel→Python direction of that
mirror — the twin of `super::select::surface_kind` — plus the method,
its docstring in the house style (a tag READ, never a verdict; the
`wrong_kind` refusal for a face or vertex name), a `.pyi` entry and a
Python row beside the `face_carrier_kind` one.

Not built by the TOPO unit that found it: `crates/pncad-py/*` is LIB's
territory and the binding's shape — whether the kind comes back as the
`CurveKind` mirror or as its `.name`, and whether it lands with the
other DOCM-era read doors or with the selector vocabulary — is LIB's
call. Announced on `work/lib/log.md` in the same PR (TOPO branch
`topo/edge-carrier-kind-readback-door`).

The binding census carries the debt meanwhile: `edge_carrier_kind` is a
`gap:` entry under the family `B-EDGE-KIND` in
`crates/pncad-py/tests/test_binding_census.py`, whose charter is the
delivery list above. Closing this row moves that entry off the roster
(into `BOUND_AS`, or off it entirely if Python spells the name
identically) and takes the `FAMILIES` charter with it — the census
fails on a chartered id no entry cites.

- 2026-11-03 — moved from LIB to PYDOOR by `git mv` when LIB closed, id and body unchanged; priced E (was legacy D) in the move (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## Merged from `python-evaluation-has-no-entity-pose-twin` (2026-12-24)

`pncad::select::entity_pose` answers the plane, axis or point that a mate would read off a named entity, or `None`. Python has no spelling. It wants a method beside `face_frame` taking the kind asked for, a shape for the three poses (`PoseValue`), a stub entry, and a row asking a ring's face for its axis and a box's face for none. Census family `B-ENTITY-POSE`.

## Merged from `python-cannot-ask-a-face-or-an-edge-for-its-corners` (2026-12-24)

`pncad::select::boundary_corners` gives a named face's or edge's boundary, edge by edge (`BoundaryEdge`: two named ends with positions, and a circle's centre). Python can list and place every vertex, and cannot ask which bound a face. It wants a method beside `vertex_position`, a row shape, a stub entry that says that an edge with an unnamed end is left out, and a row over a box face and a round edge. Census family `B-BOUNDARY-CORNERS`.

## Added 2026-12-29: `faces_share_area` (PR 11297)

`pncad::select::faces_share_area` says whether two named faces would share area once the body of the first is moved, or `None` where they do not lie on one carrier or nothing decides it. The viewer asks it before it brings two sides level. Python has no spelling. It wants a method beside `face_frame` that takes a rigid motion, a stub entry, and a row asking a box over a plate, on it and beside it. Census family `B-FACES-SHARE-AREA`.
