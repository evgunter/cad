---
id: an-extrudes-side-wall-has-no-name-door
kind: issue
title: An extrude's wall over a given sketch side has no name door, where a revolve's band has one: the top of a box is found by reading normals
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by DEMOS drawing the clevis's ear down to its foot (`demos/tour/src/clevis.rs`, `top_of`, 2026-12-26).

The scene has a rectangle extruded, and wants its top face: the wall over the rectangle's top side, which the author has just written (`Role::piece(2)`). Nothing says that in one call:

- **Minting.** A revolve has `band(node, piece)`, `band_rim` and `meridian_vertex` (`crates/editor-core/src/names/role.rs`, on the façade in `pncad::select`). An extrude's wall is `RoleSeg::Lateral(PieceRun)` in the same way, and has no such function. An author would build the `StableName` and its run by hand.
- **Selecting.** `SegPat` (`crates/editor-core/src/names/select.rs`) constrains a segment's tag, its end and its sub-names, and a wall's piece is none of these. `SegPat::tag(SegTag::Lateral)` answers all four walls.
- **By geometry.** No `GeomPred` asks which way a face faces in the space. `FaceLean` reads its pull off one of the body's own planar faces: against a cap, all four walls answer alike, and against a wall, that wall has to be named first.

So the scene reads every face's frame and keeps the one whose outward normal is up.

**Done when** the wall over a profile piece is minted by a function beside `band`, in Rust and in Python, and the scene's `top_of` is that call.
