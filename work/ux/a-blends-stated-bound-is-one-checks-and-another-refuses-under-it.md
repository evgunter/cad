---
id: a-blends-stated-bound-is-one-checks-and-another-refuses-under-it
kind: issue
title: a blend's 'under 50 mm' is the clearance check's bound, and in about a quarter of cases another check refuses a size under it
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---


## Finding

The delta review of PR 9168 (`ux/failure-at-site`, at cb979d5e51)
probed about 950 blend requests: single and two-edge requests on a
plate, a parallelogram, an L, holed plates and a spike. Of the 602
refusals that stated a bound ("under X", carried by the size lever),
167 were refused at 0.999 × X by a different decision:

- a parallelogram's cap-edge chamfer reads "under 10 mm", then
  `fillet3_ring_clearance` refuses 9.99 mm;
- an L's cap edges read "under 20 mm", then "trimline meets its end
  face's plane past the rim";
- a two-edge plate gets "two band ends set their feet along one edge".

The design (`a-failure-reads-in-kernel-vocabulary`, "How far": "Where
the decision can state a bound that passes, it rides the lever")
states each decision's own bound. A person reads "under 50 mm" as
"50 mm fits", so in about a quarter of these cases the second try is
refused for a reason they were never told.

The tests live in
`crates/editor-core/tests/a_failure_is_one_value.rs`, on PR 9168's
branch once it takes the reviewer's tests. The review's report says
how to drive each case.

## Question

What a sized lead says when the kernel can bound only the decision
that refused:
- the decision's bound, worded as that check's alone;
- a bound over every decision the size meets, which the kernel would
  have to compute;
- or the bound, plus a note when a size under it is still refused.

A design fork: designers, then Ev.

## Closed (2026-12-24, tracker clean-up): fixed

The refusal states no check's bound any more. PR 9168's later round has
the blend door search for a size and build it (`bound_that_holds`,
`crates/sweep/src/blend/build.rs`), and the lead says that size, "49.9
mm builds" (`Offer::bound`, `crates/viewer/src/recourse.rs`), or none.
The screen's own number is only where the search starts
(`ClearanceFit::candidate`, shown by nothing). What the search costs is
`a-blend-refusals-search-can-cost-fifty-builds`.
