---
id: at-a-wedge-0-rulings-end-vertex-the-second-order-arm-reads-undecided-at-every-depth
kind: issue
title: At the end vertex of a wedge-0 (End) ruling between a plane and a cylinder tangent along it, the second-order arm reads Undecided at every depth, so the pair splits to the floor and refuses SecondOrder
status: dispatched
opened: 2026-12-10
priority: P1
cost: M
refs: [the-second-order-arm-certifies-a-declared-wedge-0-edge, the-inflection-ruling-box-refuses-budget-on-26-asks-untraced]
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

