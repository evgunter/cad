---
id: tree-rows-lead-with-raw-tags
kind: issue
title: tree rows lead with a raw tag and repeat the kind
status: closed
opened: 2026-10-31
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found driving the viewer (2026-10-31; Ev: P2). Tree rows read `Profile 1 Profile bf935d4a4c62`, `Extrude 2 Extrude 5c8b603262ca »`, `Place 8e8a553cb250`: the label, then the kind repeated, then a 12-hex tag; an unlabelled node is its kind and tag alone. The startup `Place`'s six value rows read `constraint 1: slide along x value`.

## Closed (2026-12-24, tracker clean-up): fixed

A node is now named by its label, or by its kind when it has none, and never by its tag, which its hover gives (`nodes::spelled`, `crates/viewer/src/nodes.rs`; GUI-DESIGN G4). The tree pane itself is retired for the recipe graph. A placement's value rows are in Properties, under the placement they are of.
