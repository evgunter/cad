---
id: a-union-of-a-cylinders-two-halves-keeps-the-cut-rim
kind: issue
title: The union of a cylinder's two halves keeps the cut's rim, since the merge skips the closed run of wall pieces whole
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [the-closed-run-skip-is-described-as-unfinished-and-as-the-design]
---

## What

A cylinder of radius √2 and height 2, its wall four quarter faces (6
faces, 12 edges, 8 vertices), is cut at z = 0.6 and its two halves are
united, at ε 1e-6. The union has the cylinder's volume and area, and
keeps the cut's rim: **10 faces, 20 edges, 12 vertices**, each quarter
wall in two pieces on one cylinder.

The merge is asked and skips aloud: the union's `merge_skipped` holds one
record of all 8 wall pieces, `MergeCoplanarError::PeriodClosure`. They
are one run of one carrier, which closes the ring, so
`merge_faces::merge_group` refuses the run whole
(`crates/topo/src/merge_faces.rs`). Each half's own cut skips its 4 wall
pieces the same way. Killing the rim's four edges alone would close no
period, and would leave the cylinder's own four walls.

Cut at y = 0.13 instead, the halves unite with no rim left (4 faces, 6
edges, fewer than the cylinder came with).

## Relation

- The skip is
  `the-closed-run-skip-is-described-as-unfinished-and-as-the-design`,
  which settles whether text calls it the design. This is a pose where it
  leaves an edge that the input did not have.
- `a-unions-stacked-coaxial-walls-finish-as-one-face-or-two-by-member-order`
  leaves the same kind of rim. Whether its cause is this one was not
  looked at.

## Done when

The union above has the cylinder's own 6 faces, or a ruling says that the
rim stays, written where the skip is described.
