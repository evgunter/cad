---
id: a-trimmed-spline-face-across-a-sharp-corner-of-its-wall-reads-crosses-at-two-neighbouring-points
kind: issue
title: A trimmed spline face across a sharp corner of its wall reads Crosses at two neighbouring points
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded` answers `Crosses` on a wall face that crosses
itself nowhere. The solid is `topo::test_support::barrel_solid_closed_in` on
`barrel_moved(1.0, …)`, cut at 0.3 and 0.7: the wall turns a corner outward at
its closing line, and the face over `[0.7, 1.3]` lies across it. Asked of that
face alone, f64, ε 1e-9, on PR 10576's branch:

| the corner's turn at mid-height | columns 1 and 16, `(x, ±y)` | answer |
|---:|---|---|
| 44° | `(1.1, 0.3)` | `Embedded` |
| 72° | `(0.9, 0.35)` | `Embedded` |
| 117° | `(0.4, 0.35)` | `Crosses`, at `(1 − 1.2e-10, 0)` and `(1, 0)`, 7.4e-10 m apart |
| 135° | `(0.1, 0.3)` | `Crosses`, at the same two stations |

The two stations are neighbours on the wall, not two places it comes back to.

## Reading

The one-to-one arm (`injective::monotone`) holds over no cell that has a
corner past a right angle inside it, so such cells are halved until two of
them that do not meet are within ε of each other. The verifier then tells
the two stations a coincidence. `Enclosure::joins`
(`crates/topo/src/clearance.rs`) is the guard against that: it says whether
the face itself joins the two stations within the band. It answers only for a
face that is its whole patch, where every chart rectangle between two stations
lies in the face. This face is trimmed. How the walk comes to those two
stations was read off the code and not traced.

It is P2 because the answer is false on a valid solid, and because a wall with
a corner that sharp inside one face is rare: an importer splits a face at such
a line. Main reads the same solids `Crosses` too, for the seam.

## Fix

Let a trimmed face join two stations where the path between them lies in the
face: `RegionMemo::path` already reads whether a chart path does.

## Done when

The two corners past a right angle are not told `Crosses`, and a trimmed face
that comes back to within ε of itself elsewhere still is.
