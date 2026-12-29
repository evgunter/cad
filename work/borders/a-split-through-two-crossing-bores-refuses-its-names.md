---
id: a-split-through-two-crossing-bores-refuses-its-names
kind: issue
title: A split through a block with two bores that cross refuses at naming, whether or not its plane touches anything
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---

## Scene

A block x and y from -2 to 2, z from 0 to 2, less a cylinder of radius 0.6 about
the z axis and one of radius 0.4 along y at z = 1, both right through. A `Split`
by a plane that holds the tangent, at azimuth 0.4, of the circle of radius r about
the z axis on z = 0, and leans 0.3 toward the axis. `f64`, ε 1e-9, through Python:

| r | Where the plane is | |
|---|---|---|
| 0.6 | touches the first bore's rim | refuses |
| 0.58, 0.3 | crosses the first bore | refuses |
| 0.62 | clear of that rim, and cuts the bores above it | refuses |
| 1.2 | through the second bore, clear of where the two cross | builds |

> naming reached a precision limit of the tolerance band: a split's joined piece
> lies off an operand edge its cover holds. Recourse: move the geometry so the
> joined piece lies clearly on or clearly off that operand edge

Main at `8ff984f7c` does the same. With the first bore alone the split builds.
Found by the review of PR 11226.

## Why

Read, not traced. The bores meet along spline edges. A joined piece that lies
along several operand edges reads which way it runs along each
(`Joined::runs_along` in `crates/editor-core/src/names/emit_topo.rs`), and a spline
carrier places no point (`EdgeCarrier::Unread`), so it runs with nothing. The code
takes that for a piece that lies off the edge. So the recourse is wrong as well:
nothing is near a limit, and no small move helps. The union has the same limit
(`work/splice/a-unions-flush-reading-cannot-follow-a-nurbs-carrier.md`). A split
knows more than the union does: its pieces were cut from the edge by
`split_edge`, so the direction may be on record.

## Done

When both halves build and are named, for the planes above that refuse.

## Closed

A split no longer asks a carrier which way a joined piece runs. The names of its
crossing vertices are read off the split's own records: which vertex each edge
piece starts at, and which edge each join kept
(`crates/editor-core/src/names/split_crossings.rs`). `NamingError::JoinedPieceOffRoot`
is gone with its recourse. The planes above build and are named, in
`a_split_through_two_crossing_bores_is_named.rs`. The union still reads a carrier
(`work/splice/a-unions-flush-reading-cannot-follow-a-nurbs-carrier.md`).
