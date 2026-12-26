---
id: recl-reads-one-wedge-pair-at-a-time-on-a-contact-line
kind: issue
title: recl_edges reads each wedge pair on a contact line apart, where one line cone of each solid would hold every wedge
status: closed
opened: 2026-11-01
closed: 2026-12-26
priority: P2
cost: M
---


Filed by `recl-edge-edge-composes-the-other-solids-material-beside-the-cone`'s
sweep (branch `oneread/recl-line-cone`).

## What

`crates/topo/src/boolean/recl.rs` `recl_edges`, where a solid mentions
the common ray more than once (`a_ms.len() > 1 || b_ms.len() > 1`),
pairs one wedge of each solid at a time through `resolve_edge_edge`,
whose line cone holds that wedge and the faces folded into it but none
of the solid's other wedges on the ray: the closure's own comment says
the reading is "blind to its other edges' wedges", with
`touch_rows` and the carry (`ops::Descendants`) left to reconcile a
wedge another one swallows. One line cone per solid holding every
wedge on the ray (each edge's two flanks, each a half-plane) reads the
whole material about the line once, by the same parity.

## Owed

Weigh building each solid's line cone once per contact ray from all
its mentions, and reading every wedge pair's flanks against it; or say
why reading the wedges apart is the right construction there (the
germ placing, `crossings`, is per wedge).

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Read 2026-12-26 (nothing run)

Does the code say why the wedges are read apart? Yes, in `recl_edges`' many-mention arm: "Each solid's material about the line is wedges lying apart, so a wedge the other solid's crosses is crossed whatever else lies round the line." That covers whether a pair crosses.

What the arm does with the pairs also depends on the pairing. Each germ keeps its wedge indices, and `crossed` counts the germs per wedge to choose the flanker (`onto_inside`) where one wedge crosses two of the other's. More than one germ on the ray is allowed only on a slit's line (`slit_line`), and otherwise refuses `CrossingsAlongAContactLine`. So a line cone built once per solid would still have to answer per wedge for that placing.

A touch is the case the comments leave out: the closure's comment ("blind to its other edges' wedges") and the two notes further down ("blind to the other touch") concern touches, not crossings. The next step is likely narrower than the row states: only the touch reading would gain from one cone.

## Closed, 2026-12-26 (PR 11429)

The touch reading takes one line cone of each solid now, of every sector that holds
the line at any of its vertices at the point (`recl::line_sheets`,
`EdgeEdge::touch`): every wedge on the ray, and each plane face that holds it. So a
meet of two solids that each stand on the line in two wedges records the touch that
it leaves, which it did not
(`crates/sweep/tests/ops_beside_a_blocks_own_seat.rs`).

The crossings are read apart, and that is the right construction: a germ cuts one
vertex's own boundary, and a wedge that crosses two of the other solid's has a germ
with each. One cone for both would read two crossings along the line and refuse.
`resolve_edge_edge`'s doc says so.
