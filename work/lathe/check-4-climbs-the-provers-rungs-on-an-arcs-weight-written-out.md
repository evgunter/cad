---
id: check-4-climbs-the-provers-rungs-on-an-arcs-weight-written-out
kind: issue
title: Tier 3 takes a minute or more at a symbol on a loft whose arcs differ, most of it in check 4 on the arcs' weights written out
status: open
opened: 2026-12-25
priority: P2
cost: M
---

It matters once a spline wall holds weights that are intervals (`a-spline-wall-holds-its-weights-as-enclosures`). Today the carrier's door refuses such a loft before tier 3.

**Measured** with the door open, main's walls, a square with one arc side lofted to another, v-degree 1, at `Sym<Interval>` with no box on the arc, release, one run each. "A number" enters `cos(Δ/2)` as the middle of its bracket, which moves the arc by a rounding.

| bulges | tier 3, weights as they are | tier 3, each weight a number | proofs, frozen nodes |
|---|---|---|---|
| 0.4 0.4 | 0.5 s | 0.2 s | 2213, 420; 2181, 470 |
| 0.4 0.5 | 57 s | 13 s | 2683, 810; 2635, 1609 |
| 1.0 0.9 | 83 s | 5.9 s | 2778, 817; 2704, 1097 |

With 0.4 0.6 0.5 it took 124 s, and with 3.0 2.9 it took 201 s, weights as they are. At `Interval` each takes 0.1 s. The build takes 1 to 10 s either way.

**Where.** Of 13 stacks read during the 0.4 0.5 run, every one stood in check 4: `topo::edge_wedge::edge_wedge_at`, and under it `geom_brep`'s `WedgeWalk` in 12, `chart_station_jets` in most, always in `geom_core::sym::ladder` (its `gcd`, `reduce`, `form_in` and `rungs`).

**By reading, not shown:** a station's jet divides by powers of the wall's weight function. Where two sections' arcs differ, that is a quotient in two unlike cosines, and the margin asked is seldom an identity, so each reading climbs every rung before it answers from its interval. That is `work/sym/a-margin-that-is-no-identity-climbs-every-rung-before-it-says-so.md`, met at a new caller. What is left with the weights as numbers was not looked into.

**Not a cure:** entering the weight as a number. It is a function of the bulge, and a box on the bulge needs it.

**Done when** the lofts above finish tier 3 in a few seconds at `Sym<Interval>`, with the same verdicts, or the row says what they are held back by.
