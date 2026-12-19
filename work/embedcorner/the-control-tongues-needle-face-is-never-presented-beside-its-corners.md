---
id: the-control-tongues-needle-face-is-never-presented-beside-its-corners
kind: issue
title: the control tongue, a valid plane body, is refused at the departure between B and its needle face G across S1–Tb; B, F reads Embedded once the distance path clears it, and A, G is traced to G never presented beside its corners
status: closed
opened: 2026-12-06
priority: P1
cost: M
branch: embedcorner/tongue-needle
closed: 2026-12-18
pr: 9512
---


## Finding (embed/wedge-clears, 2026-12-06)

The control tongue: `the_tongue(5·band, 1e-2, 0.2, 1.5)` in
`crates/topo/src/tongue_rows/rows.rs` (a slab whose top `A` carries a
thin wedge under `B`, closed by the wall `F` and the triangle `G`; every
face a plane). Tier 3 passes it; it is a valid body. The verdict door
refuses it at both scalars, ε 1e-9:
- the body whole: `Uncertified { B, F, Edge(Tb–Te), Departure }`,
  9 520 splits;
- the pair B, G: `Uncertified { B, G, Edge(S1–Tb), Departure }`;
- the pair B, F: `Uncertified { B, F, Edge(Tb–Te), Departure }`, 55
  splits, the same on main (`2c29c86cc`), where the body was told
  `Crosses(B, G)` before reaching it.
Pinned at those refusals by
`tongue_rows::at_{f64,interval}::rows::the_control_tongue_is_never_told_it_crosses`.

**Pairs read alone** (a reviewer's delta probe on
`embed/wedge-clears` at `29b0908fcb`): five refuse
`Uncertified { Departure }`, A, G (170 splits), B, G (6 282), B, F
(55), A, F (318), F, G (3 269); A, B is `Embedded`.

**Trace of the pair A, G (another lane, on `embed/wedge-clears`, test
profile, f64)**: the refusal on A, G is the walk's depth floor; G is never presented
beside its corners. Of 171 `first_order` reads of the pair, 86 have A
presented and G `Err(Local)`, 70 have G `Err(Structural)` (stuck at
S1), 6 have both `Local`, 9 present both (all off the corners). Of 91
`Local` exits, all in `present_plane`: 64 at the corner cone's
`positive((1−x)·l, SELF_INTERSECTION_SPAN)`, 35 at the three-line
corner's sliver-triangle branch, 24 where the cell holds vertices other
than the corner's. G is a plane needle: its far vertex stands five bands
over the line S1–Ga, so its corners open about 5e-8 rad and 1e-8 rad.
That is the trace of A, G alone.

Not traced: the body's own refusal, B, F at `Tb–Te`, nor B, G, A, F and
F, G, cell by cell (whether they stop at the same corner readings).

## 2026-12-13: on `embed/wedge-clears` merged with main `c92f4d1355`

A pair is routed to the certificate only where no distance-path clear
clears it. Main's plane-face part of a cell (`parted_on_faces`) is one
of those clears. With it, `B` against the wall `F` reads `Embedded` at
both scalars, ε 1e-9. The whole body is now refused at `B`, `G` across
their edge `S1–Tb`: `Uncertified { B, G, Edge, Departure }`, both
scalars, gate profile. `B`, `G` read alone refuses the same way. So the
body's refusal is the pair this row traced the needle face for.
