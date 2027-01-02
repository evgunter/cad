---
id: an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box
kind: issue
title: An incidence certificate lifts an edge's residual on its face to plain Interval, so over a box an identity that is zero at every member is read as wide as the box
status: open
opened: 2026-12-06
priority: P2
cost: H
---


Cut from `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it` on M29's interim (2026-12-06; `probe/briefs/M29-interim.md` on `boxfinish/briefs`, the counters on `boxfinish/reach-census` at `3490b3267a`) and the three designers' reading of it (`probe/briefs/fork-wide-support/A-M29.md`, `B-M29.md`, `C-M29.md`).

## What

An edge's residual on the face it was built on is zero at every member of a box. Its certificate bounds that residual over the edge's parameter span after converting the moving geometry to plain `Interval`, so over a box the bound is the operation-by-operation interval of an identity: the defect ERROR-DESIGN E12 was opened on, one level down, where the read door cannot reach it.

**Measured (M29, crossings of a value whose expression reaches a parameter of real width; tour 1,027 leaves, `editor-core` corpus 35,477, tilted cut 288):**

| site | tour | corpus | tilted cut |
|---|---|---|---|
| `carrier_net` (`lift_v`, harmonic) | 34,440 in 358 leaves | 219,623 in 3,340 | 43,861 in 288 |
| `within_band::measured_miss` | 19,680 in 358 | 466,392 in 3,470 | 126,528 in 288 |
| `edge_nurbs::line_plane_ends` | 0 | 173,560 in 2,802 | 56,000 in 288 |
| `pcurve_cache` (twin span hulls) | 16,400 in 358 | 22,456 in 343 | 0 |

`within_band` and `edge_nurbs` were not on the reach census's list of twelve lanes.

**Not known, and it sets the urgency:** whether any leaf is refused or split wider because of these four. A bisection whose deciding escalation is a read at plain `Interval` is 0 of 813 on the tour, 11 of 33,059 on the corpus and 4 of 161 on the tilted cut, and none of those is one of these sites, which suggests the lifted residuals still land inside the band at these widths. The census's report carries a band-at-members column for the four; read it first, and re-band this row on it.

## The unit

All three designers: the residual is formed at the pair, from the expressions the edge and the face were built with, and read through the door before anything is lifted; where the identity tier, a registration made where the edge was built on its face, or the door's first method closes it, nothing wide is handed on. Its first step is a sweep for every incidence residual that is lifted at all (two of four were missed by a census that swept by lane). One unit for the four sites.

**After the bracket unit** (`bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`): once a value's ends are the door's, every lift hands on the value's true range at all of these sites at once; the count is taken again then, and this unit is cut from what is left.

**Owed with it:** how the lanes no population crosses today are noticed on the day one is crossed (the designers ask for M29's condition kept as a standing census with those sites as its expected zeroes; whether that is a counter, a type or a debug check is the unit's to say, under DESIGN `[simple.checks]`).

`design: true` clears with PR 8421 (its clause 3 is what this unit builds).

## M29's report (2026-12-06): the lifted residuals always concluded; re-banded P2

`probe/briefs/M29-report.md` on `boxfinish/briefs`; `probe/M29-REPORT.md` on `boxfinish/reach-census` at `e251920f46`.

- **No incidence lane left an undecided read in any leaf of any population.** Where such a leaf did not certify, a read at `Sym` decided it (the read door's ground).
- **At the members:** no lifted lane's deciding quantity is inside the band at every member. The exact facts that ARE read wide (`arc_span` 32 leaves, `collinear_overlap` 9, `carrier_matches_mapped_source` 7, `carrier_endpoint_end` 7, `line_span` 2) are all reads at `Sym`, none in a lifted lane.
- **What the four sites cost today is reads, not verdicts:** of 56.0 M bracket reads in the corpus, `within_band` makes 12.4 M, `pcurve_cache` 9.8 M, `carrier_net` 8.1 M and `edge_nurbs` 6.0 M.
- **Least sure (the lane's):** whether incidence width ever costs a certificate on a curved document over a wider box. None is in these populations; the tilted cut is planar.

So the urgency question above is answered for these populations: nothing is refused or split wider because of the four sites. The row is P2 (a loose reading with no verdict lost, where it was filed P1 on the chance of one), and goes back to P1 with the first document whose leaf is refused or split on an incidence certificate's width.

Signed: (BOXFINISH orchestrator)

**`line_plane_ends` is gone.** The within-band reader asks a line's two ends against a plane and nothing else (`within_band.rs`, `line_on_plane`), each end's height read at the pair with its expression at an enclosure scalar, so no lifted pair is read there. The counts above predate this.

## Decided (2026-12-06, Ev on `[ev]` PR 8421)

Ev approved the three clauses ("the concept is good"), so the design question here is closed: the incidence certificate's residual is a quantity inside a lane that is zero at every member, and it is read at the pair, through the door. Until the lanes are generic its lift reads the door's bracket, which the bracket unit this row is parked on provides.

- 2026-12-20 — moved from BOXFINISH to READREACH now that PR 9104 (the two doors) has landed (READREACH plan, "stays on BOXFINISH while PR 9104 edits that row").

## 2026-12-23: the bracket unit landed; open

Every lift at the four sites hands on the door's bracket
(`readreach/one-view-of-ends`). The residual is still formed from lifted
operands, so an identity among them still reads as wide as those brackets
make it. The recount at the four sites is this unit's first step.
