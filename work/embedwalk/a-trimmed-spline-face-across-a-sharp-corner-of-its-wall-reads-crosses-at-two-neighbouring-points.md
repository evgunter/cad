---
id: a-trimmed-spline-face-across-a-sharp-corner-of-its-wall-reads-crosses-at-two-neighbouring-points
kind: issue
title: A trimmed spline face across a sharp corner of its wall reads Crosses at two neighbouring points
status: open
opened: 2026-12-24
priority: P3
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

## Since PR 10576: refused, and never told a crossing

The guard (`Enclosure::one_place`, which was `Enclosure::joins`) is asked of
any one face now. Two stations that the *wall* joins within the band are one
place of one sheet, whatever the trim leaves out between them. That withdraws a
witness and certifies nothing. So the two bodies above are refused, `Budget`,
and so is every corner past about 83° on this wall, which bulges besides
(on a straight one 90° is `Embedded`). The row is
`a_face_across_a_corner_at_the_seam_is_no_crossing`
(`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`).

What is left is the refusal and its price. No cell that holds the corner is one
to one, so the walk halves to its floor and spends its pairs: about ten times
the time that the wrong `Crosses` took at 2,048 pairs, and it grows with the
budget.

**Public doors make such a face**: a STEP file and one `subtract`. Whether a
face may lie across such a corner is
`work/topo/a-corner-at-a-closed-charts-closing-line-is-cut-by-no-door-and-refused-by-no-tier.md`.

## Fix

If a face may not lie across such a corner, a door cuts it there or tier 3 says
so, and no body that reaches the question has one. If it may, the certificate
needs a reading of a cell that holds a corner: the two sides each one to one,
and apart but along the line. A draft that teaches the guard how the trim cuts
the wall between two stations is on `embedgate/joined-across-a-corner`; the
guard does not need it as it stands.

## Done when

A solid with such a face is `Embedded`, or no body has one.
