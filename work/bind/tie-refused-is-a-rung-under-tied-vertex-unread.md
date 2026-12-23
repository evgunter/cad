---
id: tie-refused-is-a-rung-under-tied-vertex-unread
kind: issue
title: pncad: topo::TieRefused, TiedVertexUnread's cause, is a payload rung on no curated list and has no Python word
status: open
opened: 2026-12-03
priority: P4
cost: E
---


(EMBEDCORNER `embedcorner/tied-vertex`, PR 8097.)
`scripts/payload-rung-sweep.py --check` names the rung; its
`DISPOSITIONS` row is `argued` non-carriage, and the argument with its
falsifier sits beside the declaration (`topo::TieRefused`,
`crates/topo/src/tied_vertex.rs`).

## What

`ValidationError::TiedVertexUnread { vertex, edges, cause: TieRefused }`
names why tier 3 refused a tied vertex: `InBand` (the two edges'
relative curvature is not decided apart; recourse, its lever) or
`Unbounded` (a curvature did not read; a defect). A Python caller reads
which one out of the sentence.

## Repair shape

As `WedgeCheck`'s row says for its rung: add `TieRefused` to the
prelude's validation `pub use`, extend the carried-payloads row, and
give `ValidationError.findings` a word for the cause.
