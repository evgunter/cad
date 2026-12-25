---
id: a-pieces-gap-to-a-planes-part-and-to-a-splines-cell-is-one-reading-in-two-functions
kind: issue
title: A piece's gap to a plane face's part and to a spline face's cell is one reading in two functions, part_gap and piece_off_cell
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Both read a piece of a part against a cell of the other face as the gap
between two hulls' supports along one direction (`support_gap`), a distance
from below that needs no premise on either shape:
- `part_gap` (`crates/topo/src/clearance.rs`), an undecided cell of a plane
  face: the face's part of the cell against the piece's two ends, or its box
  where it is no line (`Stretch::extent` in `clearance/part_distance.rs`). It
  searches the direction from the normal and the line of centres.
- `piece_off_cell` (the same file), a cell of a spline face: the cell's
  restricted net against the piece's cover. It takes the direction between
  the two hulls' nearest points (`nearest_apart`), or the cell's normal where
  they meet.

They differ in the hull each takes of the piece and in how each finds its
direction, and neither difference comes from the face's kind. The cover
reads an arc more tightly than its box does, which `part_gap` lacks.

`part_gap`'s search does not serve beside a spline: put in `nearest_apart`'s
place it takes `spline_rows`' 68 readings from 491 cuts to 8,052 and loses
two of them, since its last step, `6e-5` rad, is far coarser than a band over
a metre. `nearest_apart` asks for lists of points, which a face's part and a
piece's two ends both have.

**Done when** one function reads both, with the piece kept once.
