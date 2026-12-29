---
id: a-search-over-a-box-starts-at-one-place-and-a-members-can-lead-to-another-branch
kind: issue
title: A foot's search over a box starts at one place, and a member's start can lead to another branch
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`Curve3::foot` and `foot_within` (`crates/geom/src/curves/on_carrier.rs`)
search a carrier from one start, chosen over the box: the middle of the seed
(`search_foot`), or on a conic the point's own angle, which a box about the
long axis reads at its middle (`param_near`). A member starts at its own. Where
two branches of the carrier are within the zero of each other, the two starts
can lead to one each. The box is then on at one branch, its reach is along that
branch, and a member is on at the other. Nothing is left open. main does the
same.

**Measured**, paired draws with 12 members to a box, on boxes about points of
curves whose branches are 5e-11 to 2e-9 m apart (the zero is 1e-9):

| the curve and the start | boxes on at their foot | with a member on at the other branch |
|---|---|---|
| an ellipse as narrow as that, from the point's own angle | 10,742 | 2,115 |
| a rational hairpin, the seed ±0.02 to ±0.3 wide | 8,126 | 2,281 |
| three branches, the seed as wide | 1,680 | 220 |
| a cubic hairpin, the seed exactly at its tip (6 members) | 26,293 | 445 |

With a stated seed drawn elsewhere none parts, on hairpins, on three branches or
on flat closed loops.

**How wide the callers' starts are**, by a probe over the fast sets of geom,
geom-brep, topo, sweep and editor-core and geom-brep's box rows of the slow set:
- no spline's seed is as wide as a thousandth of its domain; in geom-brep's sets
  the widest is under a billionth;
- on ellipses the start is the point's own angle, and is wide in fuzz rows alone
  that were read for it (`curve_pair::either_way_rows`), a tenth of a turn and
  more. An ellipse there does harm only where its two sides are within the zero:
  one with a short half-axis of 5e-9 or less is in one pinned row
  (`curve_pair::span_rows::a_place_that_turns_over_a_box_is_not_recorded_as_its_witness`),
  and a box that holds a point's angle and its mirror image about so sharp a tip
  is in one drawn pose of `either_way_rows`. At the tip of an ordinary ellipse
  the two angles are one place to the zero, as in
  `curve_pair::arc_held_rows::a_line_out_through_the_anchor_vertex_meets_it`,
  `curve_pair::spans_apart_rows::each_kind_of_direction_parts_a_pair_the_other_does_not`
  and `a_closed_box_reads_as_its_members::a_closed_box_of_two_conics_answers_as_its_members`.

So it stays P2: outside rows that were made for it, nothing reaches it.

The narrow ellipse need not be narrower than the zero. With `a = 1` and
`b = 2e-8`, near the tip, the box `y` in `[-1e-12, 1.1e-12]` is on at +0.0075
with a reach of 1.7e-15, and its member at `-0.9e-12` is on at -0.0075.

**Why it is the search's (ledger row F55) and no pick (F32).** Only one foot was
found, so there is no second one for the reach to hold.

**What a document would need to reach it.** A carrier within the zero of itself
away from its joins, inside one edge's interval, or an ellipse's edge round a tip
as sharp as the one above, and a foot asked there. The first is what the at-rest
gate is to refuse
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`); the second it need
not be. No body that reaches either is known.

**Seen through `curve_pair::meet`** (review of PR 12166, 2026-12-29). Beside an
ellipse's end that bends within half a zero:
- a meeting's place over a box, which that PR carries as the search's reach, does not
  hold the foot of a member on the other flank: 6 of 4,286 ovals drawn at ends from
  0.15 to 1e4 zeros, 14 of 1,319 at 0.15 to 0.6. No box that answered had a member
  that differs by it, in about 40,000;
- of 100,000 poses aimed past a turn, 3 boxes answer with nothing open and hold a
  member that refuses by `CarrierRead::Gap`, whose own search between the two flanks
  is not admitted.

**Closes when** a box whose members' starts can lead to two branches is not on at
one of them.
