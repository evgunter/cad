---
id: a-box-leafs-time-and-graph-grow-with-the-square-of-a-faces-loops-through-a-ray-lever-rebuilt-per-origin
kind: issue
title: A box-scalar leaf's time and expression graph grow with the square of the loops on one face: each ray's lever is the max over every face's reach, rebuilt at every origin
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Measured by M28 (probe lane, `boxfinish/probe-read-cost` @ `062c79b44d`,
`probe/M28-REPORT.md`; `--release`, an idle 4-core box, one thread, a
leaf the median over a drive's leaves, three drives). The document,
through the public doors: a plate with N holes on a pitch-1 grid, all
radii one parameter (0.25 ± 0.05), extruded by a second (0.5 ± 0.05).

| N | leaf, reading off | leaf, reading on | the reading's own time | reads | nodes in the leaf's graph | RSS off / on |
|---|---|---|---|---|---|---|
| 4 | 0.74 s | 0.82 s | 0.11 s | 91 | 0.34 M | 0.27 / 0.29 GB |
| 16 | 6.65 s | 9.60 s | 1.36 s | 372 | 1.94 M | 1.1 / 1.33 GB |
| 64 | 105.5 s | 124.6 s | 19.3 s | 1,473 | 19.3 M | 6.7 / 8.76 GB |

("Reading on" is the prototype reading of an expression's enclosure,
without the probe's own value side table; see the correction below.)

- **The leaf is quadratic with the reading off.** From N = 16 to 64 the
  leaf's time grows as N^1.99 and its graph as N^1.65, while the count
  of reads grows as N^0.99. Extrapolated: about 450 s a leaf at N = 128
  and 1,600 s at N = 256; memory goes first, about 60 M nodes and 27 GB
  at N = 128.
- **The reading shares the leaf's driver and never doubles it**: 14 to
  20 % of the leaf at every N.
- **One read kind is 93 % of the reading at N = 64 and answers
  nothing.** `side_at_infinity_denom` on an invalid margin, cast at the
  extrude's cap: 8 / 32 / 128 reads a leaf, each enclosing 6.4 k / 24 k
  / 95 k nodes no earlier read had enclosed, 51 ms / 0.98 s / 18.0 s a
  leaf, and every one declines.
- **The named cause** (the lane's reading of the code, not a
  measurement): the aimed ray's denominator is levered by
  `selection_ball`'s lever (`crates/topo/src/solid_contain.rs`), the greatest
  reach from the ray's origin over every face of the body. It is
  rebuilt for every origin, so each ray's margin is an expression the
  size of the body, and the body casts a ray per hole.
- **What does not grow this way**: the per-hole reads
  (`props_chart_*`, `props_face_extent`, `arc_span`) keep a reach of 80
  to 660 nodes at every N. A read's cost follows its own margin, not
  the document's history: on a chain of N holes each placed off the
  last, `dihedral_sign` reaches 3.1 to 3.5 k nodes at every hole, and
  the reading SAVES time there (N = 64: one certified leaf of 26 s
  where the reading off bisects to its budget at 114 s a leaf).

**First step**: confirm the cause by measurement (count the nodes
`selection_ball` mints per ray at N = 16 and 64, with the reading off),
then say what the lever needs to be: the body's reach from an origin
is a bound, so one bound for the body, or one read off a box of the
body, serves every origin. The `f64` lane pays the same N² in
arithmetic and it is negligible there; the cost is that every
operation at the box scalar mints a node.

Other figures from the same report, recorded here so they have a home:
- **Parameters** (12 holes, k = 1 / 3 / 6 / 12 radius parameters): a
  node costs about 1.0 + 0.066·k µs to enclose; the leaf is +14 / +26 /
  +60 % at k = 3 / 6 / 12. Extrapolated: twice the leaf at about 20
  parameters.
- **The per-leaf memo of enclosures is what makes the reading
  affordable.** A leaf's reads reach the same sub-expressions 3 to 39
  times over; without the memo the reading would cost about six times
  the leaf on the 12-hole plate. The memo is about 155 B an entry (13.0
  M entries, about 2 GB, at N = 64) and is freed between leaves.
- **Reads not yet built**, counted on the plate at N = 64: an arm
  choice the interval leaves open, 3.35 M a leaf (read from the
  expression at 1.3 µs each, 4.2 s a leaf, deciding 4.6 % of them, with
  the leaf's total unchanged because the enclosures are shared); a
  min or max open on the interval, 11.4 M (about 15 s, extrapolated); a
  domain check, 38 k.
- **Correction to the interim** (`work/boxfinish/log.md`, 12-06 02:19):
  the 94 s the prototype's leaf spent beyond its reads at N = 64 is the
  probe's value side table (`BOXFINISH_M16_VALUES`, a hash insert per
  minted operation), not the reading: 214 to 230 s with the table,
  124 to 128 s without, same verdicts and graph. Any earlier leaf-cost
  figure taken with that variable set carries the table.
