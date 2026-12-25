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
on flat closed loops. How wide a caller's seed gets in a drive is not measured.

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

**Closes when** a box whose members' starts can lead to two branches is not on at
one of them.
