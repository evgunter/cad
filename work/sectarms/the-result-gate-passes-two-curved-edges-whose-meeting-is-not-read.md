---
id: the-result-gate-passes-two-curved-edges-whose-meeting-is-not-read
kind: issue
title: The Boolean's result gate passes two curved edges whose meeting is not read, or whose sheets are not proved apart between the points read
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What

`coincident_wedges_disjoint` (`crates/topo/src/boolean/ops.rs`) reads the material of every two of a result's
curved edges that lie along one curve, and refuses an overlap. A pair whose meeting is not read is not one of
them, and passes. If such a pair does lie along one curve, and the join paired its sheets as the material does
not, the Boolean hands out a body that counts material twice along that curve. Tier 3 passes such a body.

A pair read to run along one curve is read at the points of `side_points` alone: where the curves were found to
meet, and the ends of the run. Beside a spline face the sheets turn, and could cross between those points. Tier
3′ asks a proof that they do not (`run_sheets::keep_apart`), and the gate does not.

P1: a wrong body could pass, and none is known. Refusing is no cure. Refusing every pair not read lost ten right
answers of sweep's slow rows at ε 1e-9, and every operand of two parts with rims in band of each other. Asking
the proof lost every union of two solids that touch along a cut's edge on a spline wall, a loft less a block
with that block less the loft among them.

## The gaps

- **The search runs out** (`Unsettled::Exhausted`) on two curves close beside each other all along: the two
  branches of one spiric, which share both ends (a torus cut near its inner equator); two spline edges a thin
  plate or a narrow slot apart.
- **The gap reads in band** (`MeetRead::PairGap`) where two spline edges leave one vertex nearly together.
- **Two copies of one curve on two nets** (reversed, or with a knot inserted) are not read as one curve
  (`crates/geom-brep/src/curve_pair/walk.rs`, "One spline, first"). By reading; no body is known.
- **A pair counts as read once one point is placed** (`census::curved_meeting`), even where the search refused
  on another part of it, so a run there would pass. By reading; no body is known.

In the first two the curves were not one, in every row that reached them.

- **No proof along a fitted image.** `keep_apart` reads a spline face's normal on the image of the edge in it.
  An image fitted to a cut (`Pcurve::Fitted`) gives no enclosure (`read_brackets` is `None`), so the proof
  refuses `CurvedUnread::Unreadable`, though every wedge read is clear.
  Two straight edges beside a spline face are asked the proof by the gate too
  (`census::line_wedges`), so there the same want is a refusal
  (`TouchUnread::SheetsNotShownApart`) and no pass.

## What says it now

Tier 3′ with every contact read, `validate_pseudomanifold`, names the same pairs, as `CensusUnsupported` for the
first gap and `CensusEscalated` for the second: read on the built bodies of eight of the ten rows. A Boolean
does not run it.

## Candidate

Whether two edges run along one curve asks less than where they meet. A run of two edges that are pieces of one
curve ends at an end of one of them, on the other. So two edges with fewer than two such ends share no run,
and a pair with both ends shared is told by a middle point of either. That needs a point read against a span,
and no search. It is no argument for two different splines that agree for a while and then part.

For the last gap: an enclosure of a fitted image over a piece of its span, for `keep_apart` to read. The gate
can then ask the proof.

## Done when

The gate tells each pair above apart without a search, and refuses one that it cannot tell; and it asks the
proof between the points, with the unions along a cut's edge still built
(`a_barrel_and_a_block_less_each_other_unite_to_the_two`, `crates/sweep/tests/a_cut_loft_unites_again.rs`).
