---
id: tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it
kind: issue
title: Tier 3's certified lanes lift a box value to plain Interval through its value channel, so every read in them is the operation-by-operation interval, out of the read door's reach
status: open
opened: 2026-12-06
priority: P1
cost: X
points: 24
design: true
---


Found by the reach census Ev's question on PR 7852 asked for ("how far
does this reach?"). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (its B-topo and B-geom appendices).

**The fact (read at the lifts, swept inside the lanes).** Generic code
runs at `Sym<Interval>` over a leaf's box, but tier 3's certified
lanes take a box value's interval half and go on at plain `Interval`:
- `topo`: the quadrature lane, clearance and `injective` (about 160
  reads in `injective.rs`, swept), `cell_region`, `region`; the
  station separation of `clearance::closest_pair`.
- `geom-brep`: `section_bounds`, `ssi`'s enclose and certify,
  `carrier_net`, `spline_face`.
- `editor-core`: `eval/wire.rs` hands clearance bounds on as plain
  `Interval`.
Past the lift there is no expression, so every read in these lanes is
the operation-by-operation interval and no read door can reach it.
The designers' reach lists file these lanes under what `Interval`
keeps (a box in a chart's own coordinates, an iteration's enclosure).
The census's point is that the chart cell's coordinates are
independent while the geometry bounded over the cell still moves with
the document's parameters, and that dependence is dropped at the lift.

**Not known.** Whether any document's leaf is refused, bisected or
certified wide BECAUSE of a lift (the census set reachability by type,
not by a traced document); what each lane would cost at the pair.
`check-7s-volume-reading-is-loose-over-a-box` is a study of the
quadrature lane's width, and `a-lifted-copy-reads-exact-structure-…`
one site.

**What needs deciding (design).** What the final state of these lanes
is over a parameter box: the expression carried through them, a read
at the lift, or the lift as a stated boundary of what E12's decision
covers (and then what a leaf may conclude from a lane's answer).
Weighed by the designers of the wide-support fork with a measurement
of which lifts a document's leaf actually pays for; to Ev if it
changes what E12 says.

**Price.** X, 24 points: twelve lanes, the largest (`injective`) alone
a hard row, and a design question first.

Signed: (BOXFINISH orchestrator)
