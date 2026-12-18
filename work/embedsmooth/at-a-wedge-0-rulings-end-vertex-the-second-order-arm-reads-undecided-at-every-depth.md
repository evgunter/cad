---
id: at-a-wedge-0-rulings-end-vertex-the-second-order-arm-reads-undecided-at-every-depth
kind: issue
title: At the end vertex of a wedge-0 (End) ruling between a plane and a cylinder tangent along it, the second-order arm reads Undecided at every depth, so the pair splits to the floor and refuses SecondOrder
status: closed
opened: 2026-12-10
closed: 2026-12-13
priority: P1
cost: M
refs: [the-second-order-arm-certifies-a-declared-wedge-0-edge, the-inflection-ruling-box-refuses-budget-on-26-asks-untraced, valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main, 8900]
branch: embedsmooth/wedge-end
---

## Finding

Traced by EMBEDWALK's lane `embedwalk/junction-trace` (2026-12-10) on
`embedwalk/junction-trace-probe`, MEASUREMENT ONLY. That branch is main
`2ec87308a4` with the gate's ask logged and passed. For refusing asks
it logs the near-path pairs at the floor, with the end's exit in
`injective::first_order`: the edge, `second_order_edge`'s read,
`stuck` on each side, whether there is an extent, and both
presentations. Hosted probe run 48584527325.

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling`
refuses `Uncertified { arm: SecondOrder }` at an edge on 8 asks, four
at rest and four turned. The pairs are `5v3`/`6v1` and `1v3`/`6v1`.
The plane is the box's face `y = 1`. The cylinder `6v1` is the
concave arc's wall, tangent to that plane along the inflection ruling.
Tier 3 classes the shared ruling `End` (`25v5`, `23v3`). The refusing
cells hold its end vertex `25v1` at `(0.8, 1, 0.5)`, where no tie is
kept.

At every depth to 40:
- the end's read is `EndRead::Undecided`;
- neither side is stuck, and the extent is read;
- so `end_exit` splits (`Split { SecondOrder }`), and the walk refuses
  at the floor.

The plane's cell is presented as a two-line `Pair`: a piece with its
zero at `25v1` (`Zero::Point`) and a piece along the ruling
(`Zero::Side`). The cylinder's cell is one piece read past the ruling
(`Zero::Past`). `end_parted` asks every piece of the other face to
have its zero along the edge. With the cylinder's carrier as the
separator, the plane's `Point` piece fails that. Which of
`end_parted`'s conditions fails with the plane's carrier as the
separator (the `Past` piece's zero along the ruling, or its curving
off the plane) is not traced.

## What a fix needs

Untraced past `second_order_edge`. A first step is to log
`end_parted`'s three conditions per piece at that vertex.

## Closed (2026-12-13): PR 8900's corner piece decides the end vertex

Re-measured on main `ff5ac60ca9` by lane `embedsmooth/wedge-end`, locally, MEASUREMENT ONLY. The probe was EMBEDWALK's gate-log instrument (`embedwalk/budget-remeasure-instrument`, `d134adc17f`), applied uncommitted. It had a trace in `second_order_edge`, a log at the walk's depth floor, and one more ask per solid: `clearance::embedded` over just the two faces of each Plane/Cylinder edge. None of it was committed or pushed.

**The refusal is gone.** `a_box_along_an_inflection_ruling` reads 350 `Embedded`, 40 `Crosses` and 64 `Departure` over the gate's 454 asks. No ask refuses `SecondOrder`, and no pair at the floor names that arm. Pair by pair, all 1,104 two-face Plane/Cylinder asks read `Embedded`. That includes both of this row's pairs across the `End` ruling: `5v3`/`6v1` across `25v5`, and `1v3`/`6v1` across `23v3`.

**Per piece, at the end vertex `25v1`, as the trace read `end_parted`:**
- **The plane's carrier as the separator never parts a pair at the vertex.** The cylinder's cell holding `25v1` runs on along the ruling past the vertex, so it is presented `Zero::Past(XLo, [ruling], whole)`. `tangent_along` admits only a side or a curve, and `curving` reads no `Past`. Refusing it is right. The carrier arm's separating face lies wholly on its zero set, so a past side's points beyond the shared cell may be points of that face (`past_read`: "never in the carrier arm").
- **The cylinder's carrier as the separator parts both of the plane's pieces at shallow depth.** The plane's cell is a two-line `Pair`:
  - The piece along the ruling (`Zero::Side`) is on the edge, and κ is decided positive, e.g. `[0.46, 2.5]`.
  - The piece at the corner (`Zero::Point(…, 25v1)`) is the cone between the line `z = 0.5` and the ray. Since PR 8900, `end_parted` admits it at one of the edge's ends and reads it by `cornered`. Its enclosure narrows with the cell: `[−3.75, 1.25]`, then `[0, 1.25]`, then `[0.18, 1.25]`. It decides positive once the plane's piece is about 0.14 × 0.06. That is about the fifth split.
  - Before PR 8900, `end_parted` asked every piece's zero to lie along the edge. The `Point` piece failed that at every depth, and the `Past` piece failed under the plane. That was this row's `Undecided`.

**Attribution, mutation-checked.** With `end_parted`'s `Zero::Point` arm forced to `false`, the solid-wide counts are unchanged: these asks end on the walk's `Crosses`, which stops the walk first. The two-face ask `5v3`/`6v1`, however, spends the whole pair budget and refuses `Budget { Pairs: 65536 }`. Since PR 8930 put the depth floor on the cell's area, it no longer reaches the floor as `SecondOrder`. With main's code that ask reads `Embedded`.

The corner reading is pinned in `injective.rs` by `a_corner_at_a_seams_vertex_leaving_its_line_is_read_at_second_order` and `a_high_corner_is_read_by_its_own_quadrant`. Both call `end_parted` with a `Zero::Point` piece at one of the edge's ends. Its arm reads no edge class, so a vertex of an `End` edge is read on the same line as a vertex of a `Seam`. Forcing that arm to `false` turns both red locally. No gate row can pin this fixture: main's `AtRestBody::validate` does not ask the door (`valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`).

**Soundness of the reading at this site.** The cylinder `6v1` lies on its own carrier ψ. The plane `y = 1` is tangent to ψ along the whole ruling, so at the shared vertex the corner piece's rate off ψ is zero. Within its cone, ψ restricted to the plane is `(x − 0.8)²/(2r)` to second order, which is positive along both bounding directions. So `cornered`'s floor `L` is positive. The piece meets ψ only at `25v1`, and the side piece meets it only on the ruling. That is the shared cell.

**What the eight asks meet now.** The eight asks this row named now end on `Crosses` at `6v1` against a third face, `d = 2.276e-10`: `6v1`/`14v5`, `6v1`/`12v3` and `6v1`/`10v5`. That is the second set of `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`, where evidence is added. Nothing about the end vertex is left open.
