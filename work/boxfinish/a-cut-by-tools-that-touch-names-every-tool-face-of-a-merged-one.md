---
id: a-cut-by-tools-that-touch-names-every-tool-face-of-a-merged-one
kind: issue
title: A cut by a tool whose solids touch names each piece for every tool face of a merged one, met or not
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-27
branch: boxfinish/what-a-region-meets-of-an-operands-face
---


**Found** by the review of PR 11693, in the kernel's holdings against sampled area, and in a document. Main has it too.

A cut reads a tool whose solids touch as one material. A face of that material can be the merge of flush faces of two of the solids. `Through::tool_faces` (`crates/topo/src/boolean/material.rs`) replaces it, in what a finished face holds, by **all** the tool's faces that it was made of, and nothing reads the finished face against each of them.

**The least shape.** The bar with a step and a groove of `parted_merge_rows::ONE_STEP`, less an assembly of two boxes from z = 1 up that touch at y = 2, over the groove's apex: one over y −1 to 2, the other over y 2 to 6. The top is parted along the apex. The half over y 0 to 2 is said to hold the bottom of the box over 2 to 6, and the other half the bottom of the box over −1 to 2. In a document the names of both halves cite both boxes.

It needs no parting: two towers cut by one such tool, each under one of the boxes, show it.

`Holdings` promises "exactly the set of member faces whose area it holds", and names/README N2 defines a name by the finished body and the members, so both are broken here.

## Two answers to what a face holds

After such a cut `Holdings` and `FaceDescent::held` differ on one result. The holdings expand a face of the material to all its tool faces. `Through::restate` reads each piece of a parted face back through `PartedRegions::rekey_b`, which maps a face of the material to **one** tool face, the first by key. No caller asks `FaceDescent::held` of such a result today. The at-rest check asks it of an intersection, which reads no tool as material.

**Done when** each finished face of a cut by tools that touch holds the tool faces that it meets in area and no other, `FaceDescent::held` says the same, and the shape above is a row, in the kernel and by name.

## Closed

What a region of such a cut holds of the tool is read (`Through::read_regions`, `crates/topo/src/boolean/material.rs`). A face of the material that holds one of the tool's faces is that face. One that holds several is asked, face by face, which of them the region meets: a face or a lost face by area, a line along a length. `boolean/descent.rs`'s `met_by` is the one function that asks it, for a pair's operands, a fold's members and a cut's tool alike. A reading left open stays a refusal: where the boxes touch within the band of a wall, off it, the cut refuses, as it does with the boxes listed.

`FaceDescent::held` answers from the same reading, and the part of a lost region that each of several faces holds is read against the tool's faces.

The rows are `boolean/tool_region_rows.rs`, and by name `a_cut_by_an_assembly_names_each_box_where_it_cut.rs`.
