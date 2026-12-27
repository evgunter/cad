---
id: a-cut-by-tools-that-touch-names-every-tool-face-of-a-merged-one
kind: issue
title: A cut by a tool whose solids touch names each piece for every tool face of a merged one, met or not
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
---


**Found** by the review of PR 11693, in the kernel's holdings against sampled area, and in a document. Main has it too.

A cut reads a tool whose solids touch as one material. A face of that material can be the merge of flush faces of two of the solids. `Through::tool_faces` (`crates/topo/src/boolean/material.rs`) replaces it, in what a finished face holds, by **all** the tool's faces that it was made of, and nothing reads the finished face against each of them.

**The least shape.** The bar with a step and a groove of `parted_merge_rows::ONE_STEP`, less an assembly of two boxes from z = 1 up that touch at y = 2, over the groove's apex: one over y −1 to 2, the other over y 2 to 6. The top is parted along the apex. The half over y 0 to 2 is said to hold the bottom of the box over 2 to 6, and the other half the bottom of the box over −1 to 2. In a document the names of both halves cite both boxes.

It needs no parting: two towers cut by one such tool, each under one of the boxes, show it.

`Holdings` promises "exactly the set of member faces whose area it holds", and names/README N2 defines a name by the finished body and the members, so both are broken here.

## Two answers to what a face holds

After such a cut `Holdings` and `FaceDescent::held` differ on one result. The holdings expand a face of the material to all its tool faces. `Through::restate` reads each piece of a parted face back through `PartedRegions::rekey_b`, which maps a face of the material to **one** tool face, the first by key. No caller asks `FaceDescent::held` of such a result today. The at-rest check asks it of an intersection, which reads no tool as material.

**Done when** each finished face of a cut by tools that touch holds the tool faces that it meets in area and no other, `FaceDescent::held` says the same, and the shape above is a row, in the kernel and by name.
