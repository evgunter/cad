---
id: an-edge-join-over-a-box-walks-where-its-witness-carries-so-a-cut-that-touches-a-rim-is-left-open
kind: issue
title: An edge join over a box walks the ellipse where its witness carries the parameter, so a cut that touches a cylinder's rim refuses or parts there
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
pr: 11065
---


Found answering the review of PR 10682, at eps 1e-9, on main 3c9e8ec23c and on
that PR's branch alike, at every pose below.

**Pose.** The unit cylinder, height 1, cut by a plane that touches its bottom
rim at azimuth phi and leans psi off the wall's tangent plane there (the
slivers of `crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs`). The
section is one ellipse in two arcs that meet at the touch, and on the sliver
the finish joins them into one edge. Tried at (psi, phi) = (1e-3, 0.4),
(1e-3, 2.2), (0.1, 0.4), (0.3, 2.2), (0.7, 0.4), (0.3, 1.0).

| scalar | what happens |
|---|---|
| `f64` | all six split |
| `Interval`, no parameter | all six split, each with one edge-join reading more than `f64`, and the record parts there: `geom::CarrierRead::On` is on the box's record and not on the witness's |
| `Sym<Interval>`, the height over +-1e-5 | none splits: four refuse `Finish(EdgeJoin(Undecided))` on `CarrierRead::On`; (0.1, 0.4) and (0.7, 0.4) refuse earlier, minting a chord (`DescriptionUncertified`) |

**Why.** `carried_far` (`crates/topo/src/boolean/edge_join.rs`) joins two arcs
of one stated carrier by equal bits and logs nothing. It asks
`plain_constant` of both parameters and of every value of the carrier
(`Curve3::same_content`), and a symbol or a wide enclosure is none. So the box
walks one arc's stations onto the other's ellipse, and logs or refuses what it
reads. Both arcs come from one section, and end at that section's own reading
of the point (`Period::run_end`), so the box holds the very values it cannot
compare.

**First to weigh** (BOXFINISH's orchestrator): the join holds the fact, and
measures nothing. The two arcs are chords the split minted from one reading of
the wall's section, which its pairing hands to each (`Pair::section`,
`crates/topo/src/splitting/join.rs`). If the edges kept that they are arcs of
one section, the witness and the box would join by the same fact. An edge a
cut divided has its parent for the same purpose.

**What else may cure it.** The join asks whether two values are one value at their
scalar: at the symbolic scalar, whether they are one node.
`Real::same_value` is not that question. It answers no at `Sym` on purpose,
since what it guards would drop a derivation's record
(`crates/geom-core/src/sym.rs`). An arc run backward states its values
negated, so the comparison must see `-(-x)` as `x`.

**Not looked at:** how often a body meets this. 45 random cylinders and cones
with pockets, cut once, showed no parting on an edge-join reading.

**Done** when the four poses that reach the join over the box certify there.

**Closed 2026-12-25.** An edge's carrier is one statement of a curve and how it is
read (`geom_brep::StatedCurve`), and two edges that hold one statement join by it.
The four poses split with the height over +-1e-12, 1e-7 and 1e-6, and the two at
psi 0.3 over +-1e-5 too, each leaving the witness's record. What is left:

- (0.1, 0.4) and (0.7, 0.4), whose arcs meet on the wall's seam:
  `a-split-reads-one-walls-section-once-for-each-face-of-the-wall`;
- the doors that state one curve twice, so that only equal bits join it:
  `a-door-that-states-one-curve-twice-leaves-a-box-walking-a-join-its-witness-carries`.
