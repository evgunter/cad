---
id: main-red-the-two-tipped-cones-cost-guard-row-reads-embedded
kind: issue
title: main red (slow set): the two tipped cones' cost-guard row reads Embedded, which its own doc says is the day to re-pin it
status: closed
branch: embedgate/cone-corner-alone
opened: 2026-12-06
closed: 2026-12-23
priority: P2
cost: E
---


## Finding

Found by the lane on `embed/wedge-clears` (2026-12-06) while classifying
the reds of its base, main at `2c29c86cc5`: run alone in the gate's
profile (`--profile ci --ignore-default-filter`, ε 1e-9),
`sweep::all a_cone_apex_meets_a_vertex::the_body_two_tipped_cones_share_is_refused_within_a_few_splits`
(`crates/sweep/tests/a_cone_apex_meets_a_vertex.rs:621`) fails because
the body now reads `Embedded`. The row is a cost guard on a refusal,
and its own doc says it goes red "the day the corner is read and the
body holds". So main moved under it and the red is good news that
nothing has recorded: no row in `work/` names the test.

It is in the slow set, so the PR gate does not run it.

## What is owed

- Which change made the body hold (not traced; the corner readings of
  EMBEDCORNER and EMBEDCONE landed in the window).
- The row re-pinned at what is true now: `Embedded`, in every pose and
  at both scalars if it is, with the body's validity stated, and its
  cost guard restated on the certificate's receipt.

Not checked: the other ε, and whether the same body holds in every
pose.

## Closed (2026-12-23, `embedgate/cone-corner-alone`)

Main `44c570d888` reads the body `Embedded` without that branch. Which
change made it hold was not traced, and is not owed: the row holds the
verdict now, whichever it was. The row is re-pinned `Embedded`,
in four poses at `f64`, at the default ε, 1e-6 and 1e-12, as
`the_body_two_tipped_cones_share_is_embedded`; the operands are `f64`
alone. That two parts stuck at one vertex are refused with no walk to the
depth floor is held by `topo`'s
`stuck_parts_are_refused_together_only_at_a_common_point`.
