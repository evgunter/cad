---
id: a-paths-parity-against-a-certified-arc-logs-the-pair-walks-halvings-so-a-box-parts-from-its-members
kind: issue
title: A path's parity against a certified arc logs the curve-pair walk's halvings, so over a box its record parts from its members'
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by the review of PR 11975 and run again on its head b4f5b7dee86, hosted, ε 1e-9. **The answers agree.**
No body reaches this reading over a box today: a ring on a spline wall is not wound at an interval's
points (`a-spline-walls-ring-is-not-wound-at-an-enclosure-scalar`).

A path's parity against an arc that the curve-pair table reads (`certified_flips`,
`crates/topo/src/ring_path.rs`) leaves the whole walk of `geom_brep::curve_pair::meet` on the record:
some 900 verdicts of `PairWalkRead` for one bit. The walk halves a piece by its enclosure's width, so
over a box it may halve where a member has already read the two pieces apart.

**Measured.** Loops of 17 shapes on five flat spline walls, each edge moved over a box of half width
1e-12 to 1e-7 and read at the box and at five members of it. 3,641 readings decide over the box, and no
member answers otherwise. Two of them part in the record from all five members:

| loop | wall | half width | first verdict that parts | verdicts, box and member |
|---|---|---|---|---|
| a circle's arc and its chord | cubic, transposed | 1e-10 | 584: `Piece` against `Clear` | 959 and 909 |
| a spiric's arc and its chord | cubic | 1e-10 | 431: `Piece` against `Clear` | 879 and 868 |

One end of each path stands 30 ε off the loop.

**What it would cost**: a leaf that certifies on this reading parts from its witness, though both home the
ring alike. `a-rings-side-logs-every-clearance-it-read-so-its-record-moves-with-how-far-it-halved`
(closed) is the same fault in `ray_parity_as`, and its cure was to ask one question through the reader door,
the halvings its attempts.

**Done when** the parity of a path against an arc is one verdict on the record, or the row says why
this reader does not need it.
