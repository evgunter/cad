---
id: a-search-from-a-hairpins-tip-goes-to-either-branch-and-nothing-says-so
kind: issue
title: A search from a hairpin's very tip goes to either branch, and a box hands on one with nothing left open
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`Curve3::foot_within` (`crates/geom/src/curves/on_carrier.rs`) searches a
spline from the caller's seed, and from an end of the held interval where the
end is near enough. On a cubic hairpin whose branches are within the zero of
each other, from a seed exactly at the tip, the search steps to either branch
as the point's height rounds. A box settles on one branch and is on there; a
member of it settles on the other. Neither is left open, and the foot's reach
is along its own branch.

**Measured**, on boxes about points of hairpins 5e-11 to 2e-9 wide, a quarter
of them seeded at the tip (0.5) and six members to a box:

| draw | boxes on at their foot | with a member on at the other branch |
|---|---|---|
| 60,000 boxes | 26,293 | 445, all of them seeded at the tip exactly |
| 60,000 others | 27,067 | 571, nearly all seeded there |

A seed drawn between 0.45 and 0.55 parts none of 39,635.

**Why it is the search's (ledger row F55) and no pick (F32).** Only one foot
was found: the search read one seed and the other branch was never a
candidate, so there is no second foot to tie with, and `Foot::covering` has
nothing to cover. A pick's cure is a reach over both of its candidates. This
one needs the search over a box to see that its step's sign is open, or the
admission to see the other branch.

**What a document would need to reach it.** A carrier that comes within the
zero of itself away from its joins, inside one edge's interval, and a foot
asked from the tip's own parameter. A body with such an edge is what the at-rest gate
is to refuse
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`). No body that
reaches it is known.

**Closes when** a box whose members can settle on two branches from one seed is
not on at one of them, or the at-rest gate refuses such a carrier and this
row's draw is pinned as out of the kernel's inputs.
