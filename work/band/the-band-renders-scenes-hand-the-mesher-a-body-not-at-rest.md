---
id: the-band-renders-scenes-hand-the-mesher-a-body-not-at-rest
kind: issue
title: docs/renders/band-2026-11/scenes.rs does not compile: the mesher takes an AtRestBody now
status: open
opened: 2027-01-02
priority: P4
cost: E
---

## What

`docs/renders/band-2026-11/scenes.rs:153` hands `pncad::mesh::tessellate` a
`&Body<f64>`, and that door takes an `&AtRestBody<f64>` now
(`crates/mesh/src/tessellate.rs:174`). So `make-stl.sh` cannot build the
scenes, and the folder's pictures cannot be made again. Nothing compiles the file in
CI, since the script builds it in a throwaway crate. Found while PR 11591 changed
how the scenes take their tolerance.

## Done when

`make-stl.sh` runs to its end on main, or the folder says at which commit it ran.
