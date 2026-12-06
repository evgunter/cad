---
id: tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it
kind: issue
title: Tier 3's certified lanes lift a box value to plain Interval through its value channel, so every read in them is the operation-by-operation interval, out of the read door's reach
status: parked
opened: 2026-12-06
priority: P2
cost: H
design: true
blocked_on: [bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand]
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

## M29 and the re-cut (2026-12-06)

M29's interim (`probe/briefs/M29-interim.md` on `boxfinish/briefs`) answers "not known" above for three populations (the tour, the `editor-core` corpus, the tilted cut; 36,792 leaves):

- **Crossed at width:** the incidence certificates (four sites, two of them not among the twelve lanes here), the quadrature lane (4,960 crossings in 159 corpus leaves; every leaf of the tilted cut) and the clearance engine (70 in 22 corpus leaves).
- **Never crossed at width:** `injective`, the loop winding, `section_bounds`, `ssi`'s enclose and certify, `spline_face`, `cell_region`, the volume walk's and the quadrature's re-entries (`from_computed`), and the clearance bounds `wire.rs` hands on.
- **What a lift decides:** a bisection whose deciding escalation is a read at plain `Interval` inside a `Sym` leaf is 0 of 813 (tour), 11 of 33,059 (corpus; the clearance margin) and 4 of 161 (tilted cut; `positive_volume_exact` in the quadrature lane, clear of the band at every member).

**The designers** (`probe/briefs/fork-wide-support/A-M29.md`, `B-M29.md`, `C-M29.md`), all three: the state (PR 8421's clause 3: over a parameter box a lane computes at the pair) does not change; the order and size of the work do. The row's price was set by lanes no population crosses.

**Re-cut:**
- The incidence certificates are their own row, first: `an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box`.
- **This row keeps the quadrature lane and the clearance engine**, and only if their deciding reads survive the bracket unit: the tilted cut's four are clear of the band at every member, the kind a value's true range cures. It is parked on the bracket row and the count is taken again when that lands.
- **The lanes never crossed stay here as their final state, unbuilt**, each until a driven population crosses it at width; building them now would be building for a case not yet met.
- **Re-priced** from P1 X (24 points) to P2 H: two lanes, conditional on a re-count. One designer would have kept the price with the triggers; the row's band says what is left in it once the incidence certificates are out.

## M29's report (2026-12-06): what a lift costs where it decides

`probe/briefs/M29-report.md` on `boxfinish/briefs`.

- **The quadrature lane:** 4 leaves of the tilted cut (the ±0.2 and ±0.4 roots and ±0.4's halves). `positive_volume_exact` reads one sign, clear of the band, at the centre and both ends of each; subdivision cures it (4 splits, no verdict).
- **The clearance engine:** 11 corpus leaves, all in two `m10_6_clearance_assertion` rows (`clearance_margin`, 54 undecided reads in 21 leaves). Whether the members answer is unknown: the clearance lane does not run at `f64`.
- **The cell region:** `cell_region_vertex_gap` is undecided at plain `Interval` in 62 reads over 21 corpus leaves, none of them the deciding read of a bisection.
- Outside the three rows that drive with the expression off, no other predicate is undecided at plain `Interval` inside a leaf, and the tour has none.
- Not run: the slow set and the ignored probes, the nightly's longer chains, and members past the per-drive budgets (1,565 corpus leaves, 137 tour leaves).

Signed: (BOXFINISH orchestrator)
