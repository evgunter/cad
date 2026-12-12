---
id: a-pierces-bisector-plane-is-keyed-by-its-vertex-alone
kind: issue
title: the sweep's bisector plane for a pierce is keyed by its vertex alone, not by the partner face it was read on
status: open
opened: 2026-12-10
priority: P3
cost: E
---



Found by review 1 of PR 8839 (TANG U2e), which asked that the sweep's
other per-vertex records be checked for the key shape its MAJOR 1 fixed
in `reduce::LineSides` (a fact of one edge or face, keyed without it).

## What

`ContactAcc::planes` (`crates/topo/src/boolean/reduce.rs`) is a map
`(Operand, VertexKey) → usize`: the bisector plane a vertex the sweep
placed on an equal cylinder pair's partner wall lies on. It is written
in two places, `reduce::sweep_direction`'s curved lane and
`factored_crossing::factored_crossing`, each `insert`, so a second
placement overwrites the first. It is read once, in
`boolean/mod.rs` (`read_pierces`), as
`planes.get(&(operand, c.vertex))` for a contact `c` whose face is
`c.face`: the face the plane was read against is not checked.

A vertex placed on two partner walls that belong to different equal
cylinder pairs would read one pair's plane index against the other's
face. Two faces of one wall share its carrier and so its planes, so
this needs two different partner walls meeting at the vertex.

`ContactAcc::charts`, the other such record, is keyed with its face
`(Operand, VertexKey, FaceKey)` and keeps the first placement, so it
does not have this shape.

## Not known

Whether any pose reaches it: no row places one vertex on two partner
walls of different pairs. Not demonstrated.

Done when the record is keyed by the face (or the pair) it was read
against and read by it, or a row shows the two-wall placement cannot
reach the pierce pass.
