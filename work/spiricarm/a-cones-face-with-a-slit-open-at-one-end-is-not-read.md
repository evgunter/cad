---
id: a-cones-face-with-a-slit-open-at-one-end-is-not-read
kind: issue
title: A body whose cone face has a slit open at one end refuses, since its loop passes a vertex twice
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

Found on `borders/merged-walls-in-any-order` (PR 11252), and the same on main
`d0bc007e210`.

A block x from 0 to 8, y from 0 to 4, z from -4 to 4, less a conical bore of
radius 1 + y/4 about the y axis, is cut in two along a trench whose keel lies
on the bore's ruling at z = 0, open from y = 2 to the top
(`sides_by_level(0.25, &[(2.0, 5.0)])` in
`crates/sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs`).
The union of the two sides refuses, either one listed first:

    VolumeUncomputable { source: Face { source: ConeLoop { what: "geom_brep::ConeFaceRead::LoopVertex" } } }

The bore is one face there, and the slit is two coincident edges of its
outline from the top to the tip. On a cylinder the same body builds, with a
bore of one face.

A trench open from bottom to top builds, and filled again over y from 3 to 4
it refuses the same way.

## What is owed

The cone's closed form takes a loop that runs down one side of a slit and up
the other, as the cylinder's does.
