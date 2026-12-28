---
id: a-cell-merged-of-several-is-named-whole-where-one-of-them-is-meant
kind: issue
title: Where a fold's edge or face is made of several members' cells, a refusal's site names all of them, and a contact at two points is said to be at one
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Found by reading, while a fold step's rows were held to the halves of a wall that hold
the contact (PR 11244). Main has both. No shape that shows either is pinned.

1. **A refusal's site.** `crates/editor-core/src/eval/site.rs` spells a cell of the
   accumulation as every member cell that it is made of
   (`names::try_member_cells`). Where an earlier cut left a rod's two half walls one
   face, a refusal at a point of one half names the other as well, with that point.
2. **One edge at two points.** A step's vertex on an edge merged of two is held against
   the judged rows by its cells alone (`saying_so`, `eval/wire.rs`). Where a tool's edge
   meets the first of the two at one point and the second at another, both judged rows
   answer for each of the step's vertices. The step then says that the three share a
   point, which no judged row says. A row carries no point that would tell them apart.
