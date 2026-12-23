---
id: main-red-the-two-tipped-cones-cost-guard-row-reads-embedded
kind: issue
title: main red (slow set): the two tipped cones' cost-guard row reads Embedded, which its own doc says is the day to re-pin it
status: closed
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

**With the rest ask wired** (`embed/rest-ask-wired`, 2026-12-23) the body
refuses `Budget RunCuts` at faces `1v3` and `4v5` instead: the rest of an
ellipse edge against a cone face, whose reading spends its cuts.

**Re-pinned** (`embed/rest-ask-wired`, 2026-12-23), with the rest ask wired
and main at `964ad5b09`, whose cone door places the station beside a vertex
that the rests want: the body reads `Embedded`, in 189 splits at `f64`, ε
1e-9. The row is
`the_body_two_tipped_cones_share_is_embedded_within_a_few_splits`, its bound
twice that. Read in the one pose and at `f64` alone; the other ε and
`Interval` are not run.
