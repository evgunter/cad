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

## What a drive costs with the at-rest exception deleted, 2026-12-24

Measured by the lane of PRs 10096, 10154 and the side reading's
(`a-selections-aimed-side-read-is-repeated-on-every-missed-query`), to
price the deletion. Release, one process at a time on an idle 4-core box,
five interleaved rounds (three for `die_composed`), medians in seconds per
`drive()`, one certified leaf each. "main" is its own binary, at
`b377fe353`. Every other column is one binary with switches, cumulative:
the deletion branch (`boxfinish/delete-sweep-leaf-switch` at `d0fd214c9`)
with that main merged in. PR 10096 is on main already; its column is that
rule switched back on.

| case | main | deletion | +10096 | +10154 | +side read once | factor over main |
|---|---|---|---|---|---|---|
| `pin_in_bore#v37` | 0.39 | 2.73 | 2.22 | 1.91 | 1.97 | 5.0 |
| `pin_in_bore#v0`, eps 1e-5 | 0.48 | 2.97 | 2.47 | 2.12 | 2.12 | 4.4 |
| `kitchen_sink#v4` | 0.98 | 6.26 | 6.31 | 5.68 | 5.03 | 5.1 |
| `heat_sink#v7` | 3.21 | 8.42 | 6.18 | 6.23 | 5.35 | 1.7 |
| `measured_web#v6` | 0.61 | 0.80 | 0.80 | 0.82 | 0.80 | 1.3 |
| `die_composed#v18` | 32.0 | 31.4 | 33.0 | 32.5 | 32.4 | 1.0 |

Where the time of the last column goes, by stack samples (60 to 120 a
drive), each put in one stage and scaled to the median. Read each as good
to about 4 points of 100, and less well where a drive has 60.

| stage, seconds | pin #v37 | pin #v0 | kitchen | heat | web | die |
|---|---|---|---|---|---|---|
| between parts: each vertex placed against the other part | 0.67 | 0.57 | 2.20 | 1.38 | none | none |
| between parts: face pairs, sweeps, gap search | 0.36 | 0.39 | 1.18 | 0.84 | none | none |
| each part's own finish | 0.53 | 0.60 | 0.59 | 1.32 | 0.31 | 9.7 |
| building the parts | 0.16 | 0.25 | 0.38 | 1.50 | 0.47 | 21.1 |
| evaluator and rest | 0.24 | 0.32 | 0.63 | 0.24 | 0.02 | 1.6 |

On main `pin_in_bore#v37` spends 0.23 s building and 0.11 s completing
curves, and `kitchen_sink#v4` 0.47 s building, 0.29 s finishing parts and
0.10 s completing curves. Neither compares part with part over the box,
which is what the exception skips.

**This row's cost in it.** `selection_ball` is in 28 % of `heat_sink#v7`'s
samples, 9 % of `kitchen_sink#v4`'s and 8 % of `pin_in_bore#v37`'s,
wherever it is called from. On `heat_sink#v7` about half of that does not
depend on the origin: each face's cover, and the cover's own ball and box
(`geom::cover::Node::ball_and_box`). Holding those once per selection
changes no value and is the first half to take. One bound for the whole
body changes the lever, and is a design question.
