---
id: the-pierces-spline-lever-value-is-pinned-by-no-row
kind: issue
title: No row pins the value of a spline pierced face's lever: replacing it with no curvature reds nothing
status: open
opened: 2026-12-13
priority: P2
---


Found by PR 9148's review (`a-dual-pierces-a-spline-face-on-the-value-channel`),
2026-12-13, finding 5; filed by its fix pass.

## The finding

`topo/src/boolean/vtxfac.rs` `read_vertex_on_face` charges every
sector side it reads against a spline pierced face for the face's bend,
at the chart's certified arm (`pierced_lever`, `PierceLever::Within`).
The review's mutant replaced that lever with
`PierceLever::Everywhere(NO_CURVATURE())` (no charge at all) and ran
`topo`'s `boolean::{vtxfac, sectors, join, recl, node, insert, fan}`,
`link`, `chord_join`, `bound_side` and `splitting` rows: none went red.
A zeroed reach does red three rows. So the arm's value at a pierce is
unread by any row, on main as at the PR's head; the charge lever's own
value is pinned (`sectors.rs` `spline_charge_rows`: a mutant that reads
no curvature reds one row).

## What is owed

A pierce row whose side the charge decides: a bound leaving the pierce
point at a slope `s` with `s·reach` past the band and `s²·arm/4` inside
it, which reads its side with no charge and refuses (or ties) with the
arm's. The thin-prism fixtures of `vtxfac_spline_rows` have horizontal
edges only, at slopes the bump puts far past the charge; the row needs
an edge built at that slope.
