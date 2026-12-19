---
id: a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past
kind: issue
title: a one-sided test inside a search logs an escalation the search answers past
status: parked
opened: 2026-12-13
priority: P1
cost: H
blocked_on: [an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log]
---


## The finding

Inside a ray's walk several searches ask "is this piece proved
clear?". Proved prunes the piece; anything else halves it or takes the
general reading, which holds whichever way the test would have gone.
Asked through the classifier, "not proved" is logged as an escalation
the search then answers past, and the test's verdicts put the search's
route on the record (a box halves a piece the nominal value proves
clear whole, so the two records differ in length with no decision
turned). Weighed on PR 9097: this is DESIGN `[verdicts.consumers]`'
lane choice, "A lane choice records nothing".

## The unit (second of four; needs no ruling; waits on the reader door, PR 8457)

- A door in `geom_core::k_stats` that answers proved / not proved and
  records nothing.
- Through it: `on_carrier::walk_kept`; `curved_edges::passes`;
  `line_patch::within` and `row_parity`; `spline_face::isolate`;
  `first_count_as`'s `before` (a catch inside attempts that the
  census's `nested` pins do not list today; list it or close it
  first); `edge_meets`' span reading where its far bound overtakes the
  near one.
- The same searches serve Booleans and sections outside the reader
  door, so their routes leave those records too: say in the PR which
  pins moved and why.
- What stays possible and should be said at the door: a site that
  reads "not proved" as "false" is silent, as a lane choice is today.
- Acceptance: every `nested` line but `vertex`, `edge_meets` (gap) and
  `fold` is gone from `scripts/gates/reader-door-catches.counts`.
