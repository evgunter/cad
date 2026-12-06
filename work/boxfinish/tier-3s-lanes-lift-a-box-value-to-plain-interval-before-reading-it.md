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

## Weighed (2026-12-06, rounds 7 to 10 of the wide-support fork)

The same three designers; reports under `probe/briefs/fork-wide-support/` on `boxfinish/briefs` (`round-7-tier3.md` to `round-10.md`, `{A,B,C}-round-7.md` to `-round-10.md`). They crossed twice (round 8 on which lanes; round 9 on what a comparing reader gets) and hold one state after round 10:

- **A value that moves has one view of its ends.** For a value whose expression holds a parameter bracketed with real width, its ends, its certified bracket, its validity and a reported range are all the read door's enclosure, computed once per node per leaf. A reader that only compares (a box tree pruning) gets that same view; a second, cheaper projection was held by one designer and withdrawn (it brings the per-site question back). If pruning makes the door's cost material, the door's first method gets cheaper; no second view.
- **The lanes run at the pair.** A lane computes on geometry before it concludes; over a parameter box the only value to compute on is the pair, the chart cell's coordinates read as further bracketed symbols beside the parameters. The lift (`Interval::from_certified`, `lift::Certified*`) is not offered at the pair, by its bound. No lane is sorted into "may keep lifting": the line between cost and defect falls on quantities inside lanes (`ssi::certify` bounds a curve and also certifies a residual that is zero at every member). A pure pruning structure is not a lane: it takes ends and compares them. Until the lanes are generic, a lift at the pair reads the door's bracket: an interim, to be named one in the bracket unit.
- **Any other value is one real.** A value whose expression holds no parameter of real width (every node of a zero-width replay; fixed geometry inside a wide leaf) is read on its operation-by-operation interval alone. E6's "a witness and its zero-width replay record alike" then holds by construction. "Apply Ev's 2(a) to the zero-width record" was held by one designer and withdrawn: at a point the replay certifies the nominal build's own arithmetic.

This makes the census's reported-range, bracket-read and validity rows one change to the pair (the bracket unit), and makes this row and `param-box-certification-of-implicit-quantities` one design. M29 (crossings per lift by kind; bracket reads per leaf, pruning readers apart) orders the work and sizes the door's first method; all three say the state does not wait on it.

The text is on `[ev]` PR 8421 for Ev to see: E12's Decision (the condition, "any bracket taken of the value", and the sentence on any other value), E12's structural-question bullet, and `[scalars]`' roles sentence.
